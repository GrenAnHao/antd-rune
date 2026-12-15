//! Hover delay, gap-bridging, click, focus, and context-menu controller for [`PopupFrame`].

use std::rc::Rc;
use std::time::Duration;

use rune::{
    Align, BoolHandler, El, PointerEvent, PointerHandler, Side, StateAccess, Tx, TxHandler,
};

use crate::context::UiCtx;
use crate::store::WidgetStore;

use super::popup_frame::PopupFrame;

/// Callback invoked when [`PopupTriggerController`] requests an open-state change.
pub type OpenChangeFn = Rc<dyn Fn(StateAccess<'_>, bool, &mut Tx)>;

/// Interaction modes supported by [`PopupTriggerController`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PopupTriggerMode {
    Hover,
    #[default]
    Click,
    Focus,
    ContextMenu,
}

/// Uncontrolled trigger/popup interaction state stored per `(scope, key)` in [`WidgetStore`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PopupTriggerState {
    /// Current uncontrolled open flag.
    pub open: bool,
    /// Whether the pointer is currently inside the trigger bounds (after hover delays).
    pub trigger_hovered: bool,
    /// Whether the pointer is currently inside the popup/bridge bounds.
    pub popup_hovered: bool,
    /// Whether focus is currently within the trigger subtree.
    pub trigger_focused: bool,
    /// Whether the active open session was initiated by hover (prevents click-scrim conflicts).
    pub opened_by_hover: bool,
    /// Last window-space `(x, y)` coordinate captured from a `ContextMenu` secondary press.
    pub context_point: Option<[f32; 2]>,
}

/// Coordinates hover open/close delays, gap-bridging across trigger-to-popup spacing, click
/// toggling, focus tracking, and context-menu coordinates in [`WidgetStore`] (zero `thread_local!`).
pub struct PopupTriggerController {
    key: String,
    modes: Vec<PopupTriggerMode>,
    mouse_enter_delay: f32,
    mouse_leave_delay: f32,
    disabled: bool,
    on_open_change: Option<OpenChangeFn>,
}

impl PopupTriggerController {
    /// Creates a new controller backed by `(cx.scope(), key)` in [`WidgetStore`].
    ///
    /// Defaults to [`PopupTriggerMode::Click`] with `0.10s` enter/leave delays.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            modes: vec![PopupTriggerMode::Click],
            mouse_enter_delay: 0.10,
            mouse_leave_delay: 0.10,
            disabled: false,
            on_open_change: None,
        }
    }

    /// Sets a single trigger interaction mode.
    pub fn mode(mut self, mode: PopupTriggerMode) -> Self {
        self.modes = vec![mode];
        self
    }

    /// Sets multiple trigger interaction modes (e.g., `[Hover, Click]`).
    pub fn modes(mut self, modes: impl IntoIterator<Item = PopupTriggerMode>) -> Self {
        self.modes = modes.into_iter().collect();
        self
    }

    /// Delay in seconds before hover opens the popup (clamped `>= 0.0`).
    pub fn mouse_enter_delay(mut self, secs: f32) -> Self {
        self.mouse_enter_delay = if secs.is_finite() { secs.max(0.0) } else { 0.0 };
        self
    }

    /// Delay in seconds before hover closes after leaving both trigger and popup (clamped `>= 0.0`).
    pub fn mouse_leave_delay(mut self, secs: f32) -> Self {
        self.mouse_leave_delay = if secs.is_finite() { secs.max(0.0) } else { 0.0 };
        self
    }

    /// Disables all trigger interactions when `true`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Typed callback invoked when interaction changes the desired open state.
    pub fn on_open_change<S: 'static>(
        mut self,
        f: impl Fn(&mut S, bool, &mut Tx) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(move |s: StateAccess<'_>, open, tx| {
            f(s.downcast::<S>(), open, tx);
        }));
        self
    }

    /// Erased open-change callback variant.
    pub fn on_open_change_erased(mut self, f: OpenChangeFn) -> Self {
        self.on_open_change = Some(f);
        self
    }

    /// Returns the controller's base key.
    pub fn key(&self) -> &str {
        &self.key
    }

    /// Reads current [`PopupTriggerState`] from [`UiCtx::store()`] (touching epoch if present).
    pub fn state(&self, cx: &UiCtx) -> PopupTriggerState {
        cx.store()
            .get::<PopupTriggerState>(cx.scope(), &self.key)
            .unwrap_or_default()
    }

    /// Resolves effective open state (`false` when disabled; `controlled` overrides store state).
    pub fn is_open(&self, cx: &UiCtx, controlled: Option<bool>) -> bool {
        !self.disabled && controlled.unwrap_or_else(|| self.state(cx).open)
    }

    /// Directly updates uncontrolled open state in [`UiCtx::store()`].
    pub fn set_open(&self, cx: &UiCtx, open: bool) {
        cx.store().update(cx.scope(), &self.key, PopupTriggerState::default, |st| {
            st.open = open;
            st.opened_by_hover = false;
            if !open {
                st.trigger_hovered = false;
                st.popup_hovered = false;
            }
        });
    }

    /// Returns the last captured secondary-press window point when in `ContextMenu` mode.
    pub fn context_point(&self, cx: &UiCtx) -> Option<[f32; 2]> {
        self.state(cx).context_point
    }

    fn update_hover(
        store: &WidgetStore,
        scope: &str,
        key: &str,
        from_trigger: bool,
        inside: bool,
        controlled_open: Option<bool>,
    ) -> Option<bool> {
        let mut action = None;
        store.update(scope, key, PopupTriggerState::default, |st| {
            if from_trigger {
                st.trigger_hovered = inside;
            } else {
                st.popup_hovered = inside;
            }
            if inside {
                if from_trigger && !controlled_open.unwrap_or(st.open) {
                    if controlled_open.is_none() {
                        st.open = true;
                    }
                    st.opened_by_hover = true;
                    action = Some(true);
                }
            } else if !(st.trigger_hovered || st.popup_hovered) && st.opened_by_hover {
                if controlled_open.is_none() {
                    st.open = false;
                }
                st.opened_by_hover = false;
                action = Some(false);
            }
        });
        action
    }

    fn dispatch_open_change(
        cb: &Option<OpenChangeFn>,
        s: StateAccess<'_>,
        action: Option<bool>,
        tx: &mut Tx,
    ) {
        if let Some(next_open) = action {
            if let Some(f) = cb {
                f(s, next_open, tx);
            }
        } else {
            tx.live_only();
        }
    }

    /// Builds a close handler suitable for scrim clicks, Escape presses, and menu item selection.
    pub fn close_handler(
        &self,
        cx: &UiCtx,
        controlled: bool,
        on_close: Option<TxHandler>,
    ) -> TxHandler {
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key = self.key.clone();
        let oc = self.on_open_change.clone();
        TxHandler::from_erased(move |mut s, tx| {
            store.update(&scope, &key, PopupTriggerState::default, |st| {
                if !controlled {
                    st.open = false;
                }
                st.opened_by_hover = false;
                st.popup_hovered = false;
            });
            if let Some(cb) = &oc {
                cb(s.reborrow(), false, tx);
            }
            if let Some(ch) = &on_close {
                ch.call(s, tx);
            }
        })
    }

    /// Attaches configured `Hover`, `Click`, `Focus`, and `ContextMenu` handlers to `trigger_el`,
    /// persisting state cleanly in [`WidgetStore`].
    pub fn attach_trigger(
        &self,
        cx: &UiCtx,
        mut trigger_el: El,
        is_open: bool,
        controlled: bool,
    ) -> El {
        if self.disabled {
            return trigger_el;
        }
        let store = cx.store();
        let scope = cx.scope().to_owned();
        let controlled_open = controlled.then_some(is_open);

        if self.modes.contains(&PopupTriggerMode::Hover) {
            // Re-entering an already-open trigger uses 0ms delay so returning from popup never flickers.
            let enter_dur = if is_open {
                Duration::ZERO
            } else {
                Duration::from_secs_f32(self.mouse_enter_delay)
            };
            let leave_dur = Duration::from_secs_f32(self.mouse_leave_delay);
            let (st, sc, k, oc) = (store.clone(), scope.clone(), self.key.clone(), self.on_open_change.clone());
            trigger_el = trigger_el
                .hover_delays(enter_dur, leave_dur)
                .chain_on_hover_change_handler(BoolHandler::from_erased(move |s, inside, tx| {
                    let action = Self::update_hover(&st, &sc, &k, true, inside, controlled_open);
                    Self::dispatch_open_change(&oc, s, action, tx);
                }));
        }

        if self.modes.contains(&PopupTriggerMode::Click) {
            let (st, sc, k, oc) = (store.clone(), scope.clone(), self.key.clone(), self.on_open_change.clone());
            trigger_el = trigger_el.chain_on_press(TxHandler::from_erased(move |s, tx| {
                let mut next = false;
                st.update(&sc, &k, PopupTriggerState::default, |state| {
                    next = !controlled_open.unwrap_or(state.open);
                    if controlled_open.is_none() {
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
        }

        if self.modes.contains(&PopupTriggerMode::Focus) {
            let (st, sc, k, oc) = (store.clone(), scope.clone(), self.key.clone(), self.on_open_change.clone());
            trigger_el = trigger_el.chain_on_focus_within_change_handler(BoolHandler::from_erased(
                move |s, within, tx| {
                    let mut changed = None;
                    st.update(&sc, &k, PopupTriggerState::default, |state| {
                        state.trigger_focused = within;
                        if controlled_open.unwrap_or(state.open) != within {
                            if controlled_open.is_none() {
                                state.open = within;
                            }
                            state.opened_by_hover = false;
                            changed = Some(within);
                        }
                    });
                    Self::dispatch_open_change(&oc, s, changed, tx);
                },
            ));
        }

        if self.modes.contains(&PopupTriggerMode::ContextMenu) {
            let (st, sc, k, oc) = (store.clone(), scope, self.key.clone(), self.on_open_change.clone());
            trigger_el = trigger_el.chain_on_secondary_press_local_handler(PointerHandler::from_erased(
                move |s, ev: PointerEvent, tx| {
                    let win = ev.window();
                    st.update(&sc, &k, PopupTriggerState::default, |state| {
                        state.context_point = Some([win.x, win.y]);
                        if !controlled {
                            state.open = true;
                        }
                        state.opened_by_hover = false;
                    });
                    if let Some(cb) = &oc {
                        cb(s, true, tx);
                    }
                },
            ));
        }

        trigger_el
    }

    /// Wraps `popup_card` in a transparent gap-bridging shell anchored flush (`gap = 0`) to
    /// `anchor_key` so moving the pointer across the visual gap keeps hover state alive in
    /// [`WidgetStore`] without flicker.
    #[allow(clippy::too_many_arguments)]
    pub fn wrap_popup_hover_bridge(
        &self,
        cx: &UiCtx,
        shell_key: impl Into<String>,
        anchor_key: impl Into<String>,
        side: Side,
        align: Align,
        gap: f32,
        controlled: bool,
        popup_card: El,
    ) -> El {
        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key = self.key.clone();
        let oc = self.on_open_change.clone();
        let leave_dur = Duration::from_secs_f32(self.mouse_leave_delay);
        let controlled_open = controlled.then_some(true);

        PopupFrame::hover_bridge_shell(shell_key, side, gap, popup_card)
            .anchored_fit(anchor_key, side, align, 0.0)
            .hover_delays(Duration::ZERO, leave_dur)
            .chain_on_hover_change_handler(BoolHandler::from_erased(move |s, inside, tx| {
                let action = Self::update_hover(&store, &scope, &key, false, inside, controlled_open);
                Self::dispatch_open_change(&oc, s, action, tx);
            }))
    }
}
