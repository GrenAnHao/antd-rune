//! Floating popup card shell (`PopupFrame`) and `WidgetStore`-backed trigger-width measurement.

use std::f32::consts::FRAC_PI_4;

use rune::{Align, Color, El, Side, Transition, TxHandler, col, el, row};

use crate::context::UiCtx;
use crate::primitives::motion::MotionPrimitives;
use crate::theme_ext::AntThemeExt;
use antd_tokens::theme::AntTheme;
use antd_tokens::types::Placement;

pub use super::popup_trigger::{
    OpenChangeFn, PopupTriggerController, PopupTriggerMode, PopupTriggerState,
};

/// Width sizing policy for [`PopupFrame`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum PopupWidthMode {
    /// Hug popup content width.
    #[default]
    FitContent,
    /// At least as wide as the measured trigger width (`min_w`).
    MinTrigger,
    /// Exactly the measured trigger width (`w`).
    MatchTrigger,
    /// Fixed explicit width in logical points (`w`).
    Fixed(f32),
}

/// Ant Design elevated popup card primitive (`color_bg_elevated`, `border_radius_lg`,
/// `box_shadow_secondary`, dark-mode hairline border, anchored placement, directional transition,
/// optional 8x8 rotated diamond arrow, and `WidgetStore`-backed trigger-width synchronization).
pub struct PopupFrame {
    popup_key: String,
    anchor_key: String,
    placement: Placement,
    gap: f32,
    width_mode: PopupWidthMode,
    fallback_width: f32,
    min_width: Option<f32>,
    max_width: Option<f32>,
    max_height: Option<f32>,
    padding: f32,
    child_gap: f32,
    radius: Option<f32>,
    bg: Option<Color>,
    border: Option<(f32, Color)>,
    role: &'static str,
    label: Option<String>,
    arrow: bool,
    focus_return: Option<String>,
    preserve_focus_on_press: bool,
    apply_motion: Option<bool>,
    anchored: bool,
    on_close: Option<TxHandler>,
    children: Vec<El>,
}

impl PopupFrame {
    /// Creates an Ant Design elevated popup card anchored to `anchor_key`.
    pub fn new(popup_key: impl Into<String>, anchor_key: impl Into<String>) -> Self {
        let anchor = anchor_key.into();
        Self {
            popup_key: popup_key.into(),
            anchor_key: anchor.clone(),
            placement: Placement::BottomLeft,
            gap: 4.0,
            width_mode: PopupWidthMode::FitContent,
            fallback_width: 200.0,
            min_width: None,
            max_width: None,
            max_height: None,
            padding: 4.0,
            child_gap: 2.0,
            radius: None,
            bg: None,
            border: None,
            role: "dialog",
            label: None,
            arrow: false,
            focus_return: Some(anchor),
            preserve_focus_on_press: false,
            apply_motion: None,
            anchored: true,
            on_close: None,
            children: Vec::new(),
        }
    }

    /// Sets the popup's 12-way Ant Design [`Placement`] (default `BottomLeft`).
    pub fn placement(mut self, placement: Placement) -> Self { self.placement = placement; self }
    /// Sets gap distance in logical points from the anchor edge (default `4.0`).
    pub fn gap(mut self, gap: f32) -> Self { self.gap = gap.max(0.0); self }
    /// Configures how popup width relates to the measured trigger width in [`crate::WidgetStore`].
    pub fn width_mode(mut self, mode: PopupWidthMode) -> Self { self.width_mode = mode; self }
    /// Fallback width in points when no trigger width has been measured yet (default `200.0`).
    pub fn fallback_width(mut self, width: f32) -> Self { self.fallback_width = width.max(0.0); self }
    /// Explicit minimum width constraint in points.
    pub fn min_width(mut self, width: f32) -> Self { self.min_width = Some(width.max(0.0)); self }
    /// Explicit maximum width constraint in points.
    pub fn max_width(mut self, width: f32) -> Self { self.max_width = Some(width.max(0.0)); self }
    /// Explicit maximum height constraint in points.
    pub fn max_height(mut self, height: f32) -> Self { self.max_height = Some(height.max(0.0)); self }
    /// Inner padding around popup content (default `4.0`).
    pub fn padding(mut self, pad: f32) -> Self { self.padding = pad.max(0.0); self }
    /// Vertical spacing between child elements inside the popup card (default `2.0`).
    pub fn child_gap(mut self, gap: f32) -> Self { self.child_gap = gap.max(0.0); self }
    /// Overrides corner radius (defaults to `theme.border_radius_lg`).
    pub fn radius(mut self, radius: f32) -> Self { self.radius = Some(radius.max(0.0)); self }
    /// Overrides background fill (defaults to `theme.color_bg_elevated`).
    pub fn bg(mut self, color: Color) -> Self { self.bg = Some(color); self }
    /// Overrides popup border (`width`, `color`). Defaults to 1px `color_border_secondary` in dark mode.
    pub fn border(mut self, width: f32, color: Color) -> Self { self.border = Some((width.max(0.0), color)); self }
    /// Sets ARIA role on the popup card (default `"dialog"`, e.g. `"listbox"` or `"menu"`).
    pub fn role(mut self, role: &'static str) -> Self { self.role = role; self }
    /// Sets accessible label on the popup card.
    pub fn label(mut self, label: impl Into<String>) -> Self { self.label = Some(label.into()); self }
    /// Renders an aligned 8x8 rotated 45-degree Ant Design pointer arrow pointing toward the trigger.
    pub fn arrow(mut self, show: bool) -> Self { self.arrow = show; self }
    /// Overrides which element key receives focus back when the popup unmounts.
    pub fn focus_return(mut self, key: impl Into<String>) -> Self { self.focus_return = Some(key.into()); self }
    /// Disables automatic `focus_return`.
    pub fn no_focus_return(mut self) -> Self { self.focus_return = None; self }
    /// Preserves focus on the current field when pressing inside this popup (comboboxes/pickers).
    pub fn preserve_focus_on_press(mut self, preserve: bool) -> Self { self.preserve_focus_on_press = preserve; self }
    /// Overrides whether directional popup transition is applied (defaults to `theme.motion`).
    pub fn motion(mut self, enabled: bool) -> Self { self.apply_motion = Some(enabled); self }
    /// Controls whether [`Self::build`] attaches `.anchored_fit(...)` directly (set `false` when
    /// wrapping the card inside [`PopupTriggerController::wrap_popup_hover_bridge`]).
    pub fn anchored(mut self, anchored: bool) -> Self { self.anchored = anchored; self }
    /// Attaches an Escape-key dismissal handler onto the popup card.
    pub fn on_close(mut self, handler: TxHandler) -> Self { self.on_close = Some(handler); self }
    /// Appends one child element to the popup card.
    pub fn child(mut self, child: El) -> Self { self.children.push(child); self }
    /// Appends multiple child elements to the popup card.
    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self { self.children.extend(children); self }

    /// Records the laid-out width of `trigger_key` into [`UiCtx::store()`] scoped by `cx.scope()`,
    /// returning `true` when the width is newly recorded or changed by more than `0.5px`.
    pub fn record_trigger_width(cx: &UiCtx, trigger_key: &str, width: f32) -> bool {
        width.is_finite() && width > 0.0 && cx.store().set_trigger_width(cx.scope(), trigger_key, width)
    }

    /// Reads the last measured trigger width for `trigger_key` from [`UiCtx::store()`].
    pub fn measured_trigger_width(cx: &UiCtx, trigger_key: &str) -> Option<f32> {
        cx.store().trigger_width(cx.scope(), trigger_key)
    }

    /// Resolves popup width from measured trigger width in [`UiCtx::store()`], falling back to
    /// `explicit`, then `fallback`.
    pub fn measured_or_width(
        cx: &UiCtx,
        trigger_key: &str,
        explicit: Option<f32>,
        fallback: f32,
    ) -> f32 {
        Self::measured_trigger_width(cx, trigger_key)
            .filter(|&w| w > 1.0)
            .or(explicit)
            .unwrap_or(fallback)
    }

    /// Attaches a layout observer on a trigger element that syncs its measured width (`rect[2]`)
    /// into [`UiCtx::store()`] without unnecessary view rebuilds while closed.
    pub fn attach_trigger_width_observer(
        trigger_el: El,
        cx: &UiCtx,
        trigger_key: impl Into<String>,
        is_open: bool,
    ) -> El {
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key = trigger_key.into();
        // Refresh `last_seen_epoch` while the trigger stays mounted so closed triggers survive GC.
        let _ = store.trigger_width(&scope, &key);
        trigger_el.on_layout_any(move |rect, tx| {
            let changed =
                rect[2].is_finite() && rect[2] > 0.0 && store.set_trigger_width(&scope, &key, rect[2]);
            if !(is_open && changed) {
                tx.live_only();
            }
        })
    }

    /// Wraps `popup_card` in a transparent hover-bridge container padded along the edge facing
    /// `side` so pointer movement across `gap` never drops hover continuity.
    pub fn hover_bridge_shell(
        shell_key: impl Into<String>,
        side: Side,
        gap: f32,
        popup_card: El,
    ) -> El {
        let pad = gap.max(0.0);
        let s = el().key(shell_key.into()).child(popup_card);
        match side {
            Side::Bottom => s.pt(pad),
            Side::Top => s.pb(pad),
            Side::Right => s.pl(pad),
            Side::Left => s.pr(pad),
        }
    }

    /// Builds an Ant Design 8x8 rotated 45-degree popup pointer arrow aligned to `placement`.
    pub fn aligned_arrow(placement: Placement, theme: &AntTheme) -> El {
        let (side, align) = placement.to_side_align();
        let mut diamond = el().w(8.0).h(8.0).radius(1.5).fill(theme.color_bg_elevated).rotate(FRAC_PI_4);
        if theme.dark {
            let sides = match side {
                Side::Top => [0.0, 1.0, 1.0, 0.0],
                Side::Bottom => [1.0, 0.0, 0.0, 1.0],
                Side::Left => [1.0, 1.0, 0.0, 0.0],
                Side::Right => [0.0, 0.0, 1.0, 1.0],
            };
            diamond = diamond.border_sides(sides, theme.color_border_secondary);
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

    /// Builds the elevated popup card `El` styled from `cx.theme()` and trigger width from `cx.store()`.
    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let (side, align) = self.placement.to_side_align();
        let mut card = col()
            .key(self.popup_key)
            .role(self.role)
            .padding(self.padding)
            .gap(self.child_gap)
            .radius(self.radius.unwrap_or(theme.border_radius_lg))
            .fill(self.bg.unwrap_or(theme.color_bg_elevated));

        if let Some(lbl) = self.label {
            card = card.label(lbl);
        }
        match self.width_mode {
            PopupWidthMode::FitContent => {}
            PopupWidthMode::MinTrigger => {
                card = card.min_w(Self::measured_or_width(cx, &self.anchor_key, None, self.fallback_width));
            }
            PopupWidthMode::MatchTrigger => {
                card = card.w(Self::measured_or_width(cx, &self.anchor_key, None, self.fallback_width));
            }
            PopupWidthMode::Fixed(w) => card = card.w(w),
        }
        if let Some(mw) = self.min_width { card = card.min_w(mw); }
        if let Some(xw) = self.max_width { card = card.max_w(xw); }
        if let Some(xh) = self.max_height { card = card.max_h(xh); }
        if let Some((bw, bc)) = self.border {
            if bw > 0.0 {
                card = card.border(bw, bc);
            }
        } else if theme.dark {
            card = card.border(1.0, theme.color_border_secondary);
        }

        card = theme.apply_shadow(card, &theme.box_shadow_secondary);
        if self.anchored {
            card = card.anchored_fit(self.anchor_key.clone(), side, align, self.gap);
        }
        if let Some(ret) = self.focus_return { card = card.focus_return(ret); }
        if self.preserve_focus_on_press { card = card.preserve_focus_on_press(true); }
        if let Some(ch) = self.on_close { card = card.on_escape_handler(ch); }

        card = if self.apply_motion.unwrap_or(theme.motion) {
            MotionPrimitives::popup_transition(card, self.placement, theme)
        } else {
            card.transition(Transition::none())
        };
        if self.arrow {
            card = card.child(Self::aligned_arrow(self.placement, theme));
        }
        card.children(self.children)
    }

    /// Builds this popup card and pushes it into [`UiCtx::push_popup`].
    pub fn push(self, cx: &UiCtx) {
        cx.push_popup(self.build(cx));
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use rune::{Cx, Env, Runtime, col, el, text};

    use super::*;
    use crate::app_root::{AntApp, configure_cx};
    use crate::host::HeadlessHost;
    use antd_tokens::locale::AntLocale;
    use crate::store::WidgetStore;
    use antd_tokens::theme::ConfigProvider;

    fn rect_of<S: 'static>(rt: &Runtime<S>, key: &str) -> [f32; 4] {
        rt.elements()
            .into_iter()
            .find(|e| !e.exiting && e.key.as_deref() == Some(key))
            .unwrap_or_else(|| panic!("expected element `{key}`"))
            .rect
    }

    fn has_key<S: 'static>(rt: &Runtime<S>, key: &str) -> bool {
        rt.elements().into_iter().any(|e| !e.exiting && e.key.as_deref() == Some(key))
    }

    fn center_of(rect: [f32; 4]) -> (f32, f32) {
        (rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5)
    }

    fn step_time<S: 'static>(rt: &mut Runtime<S>, total_secs: f32) {
        let steps = ((total_secs / 0.02).ceil() as usize).max(1);
        let dt = f64::from(total_secs) / (steps as f64);
        for _ in 0..steps {
            rt.frame(dt);
        }
    }

    #[test]
    fn popup_frame_measures_trigger_width_in_widget_store_with_scope_isolation() {
        struct State {
            open: bool,
            mount_left: bool,
            tick: u64,
            store: WidgetStore,
        }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let _ = s.tick;
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let root_cx = UiCtx::new(theme.clone(), AntLocale::en_us(), s.store.clone(), Rc::new(HeadlessHost::new()));

            let mut body = row().padding(16.0).gap(24.0);
            if s.mount_left {
                let left_cx = root_cx.with_scope("left");
                let trig = PopupFrame::attach_trigger_width_observer(
                    el().key("sel-trig").w(180.0).h(32.0).fill(theme.color_bg_container),
                    &left_cx,
                    "sel-trig",
                    s.open,
                );
                if s.open {
                    PopupFrame::new("left-pop", "sel-trig")
                        .width_mode(PopupWidthMode::MatchTrigger)
                        .child(text("Left Option").key("left-opt"))
                        .push(&left_cx);
                }
                body = body.child(trig);
            }

            let right_cx = root_cx.with_scope("right");
            let right_trig = PopupFrame::attach_trigger_width_observer(
                el().key("right-trig").w(260.0).h(32.0).fill(theme.color_bg_container),
                &right_cx,
                "sel-trig",
                s.open,
            );
            if s.open {
                PopupFrame::new("right-pop", "right-trig")
                    .width_mode(PopupWidthMode::Fixed(
                        PopupFrame::measured_or_width(&right_cx, "sel-trig", None, 120.0),
                    ))
                    .child(text("Right Option").key("right-opt"))
                    .push(&right_cx);
            }
            AntApp::new(body.child(right_trig)).build(&root_cx)
        }

        let store = WidgetStore::new();
        let mut rt = Runtime::new(
            State { open: false, mount_left: true, tick: 0, store: store.clone() },
            view,
            (600.0, 320.0),
            Env::new(true, 1.0),
        );
        rt.frame(0.0);
        rt.frame(0.016);
        assert_eq!(store.trigger_width("left", "sel-trig"), Some(180.0));
        assert_eq!(store.trigger_width("right", "sel-trig"), Some(260.0));

        rt.update(|s, _| s.open = true);
        rt.frame(0.016);
        let left_pop = rt.elements().into_iter().find(|e| e.key.as_deref() == Some("left-pop")).expect("left popup");
        let right_pop = rt.elements().into_iter().find(|e| e.key.as_deref() == Some("right-pop")).expect("right popup");
        assert_eq!(left_pop.fill, AntTheme::light().color_bg_elevated);
        assert!((left_pop.rect[2] - 180.0).abs() <= 1.0);
        assert!((right_pop.rect[2] - 260.0).abs() <= 1.0);

        rt.update(|s, _| { s.open = false; s.mount_left = false; });
        rt.frame(0.016);
        for _ in 0..=crate::store::DEFAULT_GRACE_EPOCHS {
            rt.update(|s, _| s.tick += 1);
            rt.frame(0.016);
        }
        assert_eq!(store.trigger_width("left", "sel-trig"), None);
        assert_eq!(store.trigger_width("right", "sel-trig"), Some(260.0));
    }

    #[test]
    fn popup_trigger_controller_hover_delays_and_gap_bridge_prevent_flicker() {
        struct State { store: WidgetStore }

        fn view(s: &State, cx: &mut Cx<State>) -> El {
            let mut theme = ConfigProvider::new().resolve();
            theme.motion = false;
            configure_cx(cx, &theme);
            let ui_cx = UiCtx::new(theme.clone(), AntLocale::en_us(), s.store.clone(), Rc::new(HeadlessHost::new()));

            let ctrl = PopupTriggerController::new("hov-card")
                .mode(PopupTriggerMode::Hover)
                .mouse_enter_delay(0.15)
                .mouse_leave_delay(0.10);
            let is_open = ctrl.is_open(&ui_cx, None);

            let trig = ctrl.attach_trigger(
                &ui_cx,
                el().key("hov-card/trigger").w(120.0).h(32.0).fill(theme.primary.bg).child(text("Hover Trigger")),
                is_open,
                false,
            );
            if is_open {
                let card = PopupFrame::new("hov-card/card", "hov-card/trigger")
                    .anchored(false)
                    .width_mode(PopupWidthMode::Fixed(180.0))
                    .child(el().key("hov-card/item").w_full().h(36.0).child(text("Inside card")))
                    .build(&ui_cx);
                let bridged = ctrl.wrap_popup_hover_bridge(
                    &ui_cx,
                    "hov-card/bridge",
                    "hov-card/trigger",
                    Side::Bottom,
                    Align::Start,
                    8.0,
                    false,
                    card,
                );
                ui_cx.push_popup(bridged);
            }
            AntApp::new(col().padding(24.0).child(trig)).build(&ui_cx)
        }

        let mut rt_a = Runtime::new(State { store: WidgetStore::new() }, view, (400.0, 300.0), Env::new(true, 1.0));
        let mut rt_b = Runtime::new(State { store: WidgetStore::new() }, view, (400.0, 300.0), Env::new(true, 1.0));
        rt_a.frame(0.0);
        rt_b.frame(0.0);

        let (tx, ty) = center_of(rect_of(&rt_a, "hov-card/trigger"));
        rt_a.pointer_move(tx, ty);
        step_time(&mut rt_a, 0.05);
        assert!(!has_key(&rt_a, "hov-card/card"));
        step_time(&mut rt_a, 0.14);
        assert!(has_key(&rt_a, "hov-card/card"));
        assert!(!has_key(&rt_b, "hov-card/card"));

        let trig_r = rect_of(&rt_a, "hov-card/trigger");
        let card_r = rect_of(&rt_a, "hov-card/card");
        rt_a.pointer_move(tx, (trig_r[1] + trig_r[3] + card_r[1]) * 0.5);
        step_time(&mut rt_a, 0.14);
        assert!(has_key(&rt_a, "hov-card/card"));

        let (cx_p, cy_p) = center_of(card_r);
        rt_a.pointer_move(cx_p, cy_p);
        step_time(&mut rt_a, 0.16);
        assert!(has_key(&rt_a, "hov-card/card"));

        rt_a.pointer_move(tx, ty);
        step_time(&mut rt_a, 0.02);
        assert!(has_key(&rt_a, "hov-card/card"));
        step_time(&mut rt_a, 0.16);
        assert!(has_key(&rt_a, "hov-card/card"));

        rt_a.pointer_move(360.0, 260.0);
        step_time(&mut rt_a, 0.16);
        assert!(!has_key(&rt_a, "hov-card/card"));
    }
}
