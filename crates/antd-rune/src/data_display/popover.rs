//! Ant Design `Popover` floating card component emitted via `cx.push_popup(...)` with
//! `.anchored_fit`, scrim dismissal, `Escape`, `focus_return`, optional arrow, and `WidgetStore` fallback.

use rune::{Cursor, El, Transition, Tx, col, el, text};

use crate::context::UiCtx;
use crate::data_display::tooltip::placed_popup_arrow;
use crate::types::Placement;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PopoverOpenState(bool);

/// Trigger interaction mode for `Popover` (`Click`, `Hover`, `Focus`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PopoverTrigger {
    #[default]
    Click,
    Hover,
    Focus,
}

/// Floating `Popover` card mounted into `UiCtx` popup tier with `.anchored_fit`, scrim, Escape,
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

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let trigger_key = format!("{}/trigger", self.key);
        let uncontrolled = self.open.is_none();
        let is_open = self.open.unwrap_or_else(|| {
            store
                .get::<PopoverOpenState>(scope, &self.key)
                .is_some_and(|st| st.0)
        });

        let mut trigger = el().key(trigger_key.clone()).w_fit().h_fit().child(self.trigger);
        if uncontrolled {
            let st = store.clone();
            let sc = scope.to_owned();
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
                    st.update(&sc, &k, PopoverOpenState::default, |state| {
                        state.0 = !state.0;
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
                let st = store.clone();
                let sc = scope.to_owned();
                let k = self.key.clone();
                Some(rune::TxHandler::from_erased(move |_, _| {
                    st.set(&sc, &k, PopoverOpenState(false));
                }))
            } else {
                None
            };

            if let Some(ch) = close_h.clone() {
                cx.push_popup(rune_headless::scrim_handler(format!("{}/scrim", self.key), ch));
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
            cx.push_popup(card);
        }
        trigger
    }
}
