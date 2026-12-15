//! Ant Design `FloatButton` and `FloatButtonGroup` (`General`).

use rune::{Color, Cursor, El, col, el, row, text};
use rune_headless::Acts;

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::IconSource;

/// Private store key payload for uncontrolled `FloatButtonGroup` open state in `WidgetStore`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct FloatGroupOpenState(bool);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FloatButtonType {
    #[default]
    Default,
    Primary,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FloatButtonShape {
    #[default]
    Circle,
    Square,
}

/// Direction in which `FloatButtonGroup` expands its action menu (Ant Design v5.21 `placement`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FloatButtonPlacement {
    #[default]
    Top,
    Right,
    Bottom,
    Left,
}

/// Floating action button anchored to a corner of the viewport or container.
pub struct FloatButton {
    key: Option<String>,
    button_type: FloatButtonType,
    shape: FloatButtonShape,
    icon: Option<IconSource>,
    description: Option<String>,
    tooltip: Option<String>,
    badge_count: Option<u32>,
    badge_dot: bool,
    badge_overflow: u32,
    badge_color: Option<Color>,
    disabled: bool,
    flat: bool,
    progress: Option<f32>,
    right: Option<f32>,
    bottom: Option<f32>,
    acts: Acts,
}

impl FloatButton {
    pub fn new() -> Self {
        Self {
            key: None,
            button_type: FloatButtonType::Default,
            shape: FloatButtonShape::Circle,
            icon: None,
            description: None,
            tooltip: None,
            badge_count: None,
            badge_dot: false,
            badge_overflow: 99,
            badge_color: None,
            disabled: false,
            flat: false,
            progress: None,
            right: None,
            bottom: None,
            acts: Acts::new(),
        }
    }

    /// Convenience helper matching Ant Design `<FloatButton.BackTop />`.
    pub fn back_top() -> Self {
        Self::new()
            .icon(&crate::icons::VERTICAL_ALIGN_TOP)
            .tooltip("Back to top")
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn button_type(mut self, ty: FloatButtonType) -> Self {
        self.button_type = ty;
        self
    }

    pub fn primary(mut self) -> Self {
        self.button_type = FloatButtonType::Primary;
        self
    }

    pub fn shape(mut self, shape: FloatButtonShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    /// Ant Design v6 canonical alias for `description` (`<FloatButton content="..." />`).
    pub fn content(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    pub fn tooltip(mut self, tip: impl Into<String>) -> Self {
        self.tooltip = Some(tip.into());
        self
    }

    pub fn badge(mut self, count: u32) -> Self {
        self.badge_count = Some(count);
        self.badge_dot = false;
        self
    }

    /// Displays a compact indicator dot badge (matching `badge={{ dot: true }}`).
    pub fn badge_dot(mut self, dot: bool) -> Self {
        self.badge_dot = dot;
        self
    }

    /// Overflow threshold for numeric badges (default `99`, displaying `99+`).
    pub fn badge_overflow(mut self, max: u32) -> Self {
        self.badge_overflow = max;
        self
    }

    /// Custom badge fill color (matching `badge={{ color }}`).
    pub fn badge_color(mut self, color: Color) -> Self {
        self.badge_color = Some(color);
        self
    }

    /// Disables the floating button (Ant Design v6.4 `disabled`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Suppresses individual elevation shadow and outer border (for seamless placement inside `FloatButtonGroup::static_group`).
    pub fn flat(mut self, flat: bool) -> Self {
        self.flat = flat;
        self
    }

    /// Renders a scroll-progress ring perimeter on `BackTop` (`0.0..=1.0`, Ant Design v6.6 `showProgress`).
    pub fn progress(mut self, ratio: f32) -> Self {
        self.progress = Some(ratio.clamp(0.0, 1.0));
        self
    }

    pub fn pinned(mut self, right: f32, bottom: f32) -> Self {
        self.right = Some(right);
        self.bottom = Some(bottom);
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }

    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut rune::Tx) + 'static) -> Self {
        self.acts.press_tx(f);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let size = 40.0;
        let radius = if self.flat {
            0.0
        } else {
            match self.shape {
                FloatButtonShape::Circle => size * 0.5,
                FloatButtonShape::Square => theme.border_radius_lg,
            }
        };
        let (bg, hover_bg, fg) = if self.disabled {
            (
                theme.color_bg_container_disabled,
                theme.color_bg_container_disabled,
                theme.color_text_disabled,
            )
        } else {
            match self.button_type {
                FloatButtonType::Default => {
                    (theme.color_bg_elevated, theme.color_fill_alter, theme.color_text)
                }
                FloatButtonType::Primary => (
                    theme.primary.base,
                    theme.primary.hover,
                    theme.components.button_primary_color,
                ),
            }
        };

        let mut btn = col()
            .role("button")
            .w(size)
            .min_h(size)
            .py(4.0)
            .center()
            .gap(2.0)
            .radius(radius)
            .fill(bg)
            .focusable(!self.disabled)
            .keyboard_focus_only()
            .press_on_return();
        if !self.disabled {
            btn = btn
                .hover_fill(hover_bg)
                .cursor(Cursor::Pointer)
                .focus_ring(3.0, 1.0, theme.primary.border);
        } else {
            btn = btn.disabled(true).cursor(Cursor::NotAllowed);
        }
        if !self.flat {
            btn = theme.apply_shadow(btn, &theme.box_shadow_secondary);
        }

        if let Some(ratio) = self.progress {
            if self.shape == FloatButtonShape::Circle {
                let arc = crate::feedback::circular_arc::build_circular_arc(
                    crate::feedback::circular_arc::CircularArcSpec {
                        size,
                        stroke_width: 2.0,
                        start_rad: -std::f32::consts::FRAC_PI_2,
                        sweep_rad: std::f32::consts::TAU,
                        frac: ratio,
                        success_frac: None,
                        cap: crate::feedback::circular_arc::ArcCap::Round,
                        steps: None,
                        trail_color: theme.color_border_secondary,
                        active_color: theme.primary.base,
                        success_color: theme.success.base,
                        gradient_stops: None,
                    },
                )
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0));
                btn = btn.child(arc);
            } else {
                let ring_c = if ratio > 0.01 {
                    theme.primary.base
                } else {
                    theme.color_border_secondary
                };
                btn = btn.border(2.0, ring_c);
            }
        } else if !self.flat && (self.button_type == FloatButtonType::Default || self.disabled) {
            btn = btn.border(1.0, theme.color_border_secondary);
        }
        if let Some(key) = &self.key {
            btn = btn.key(key.clone());
        }
        let default_ic: IconSource = (&crate::icons::FILE_TEXT).into();
        let ic_name = self
            .icon
            .as_ref()
            .unwrap_or(&default_ic)
            .name()
            .unwrap_or("FloatButton");
        if let Some(tip) = self.tooltip.as_deref().filter(|s| !s.trim().is_empty()) {
            btn = btn.help(tip.to_owned()).label(tip.to_owned());
        } else if let Some(desc) = self.description.as_deref().filter(|s| !s.trim().is_empty()) {
            btn = btn.label(desc.to_owned());
        } else {
            btn = btn.label(ic_name);
        }

        if let Some(custom_ic) = self.icon {
            btn = btn.child(AntIcon::new(custom_ic).size(18.0).color(fg).build(cx));
        } else if self.description.is_none() {
            btn = btn.child(AntIcon::new(default_ic).size(18.0).color(fg).build(cx));
        }
        if let Some(desc) = self.description {
            btn = btn.child(
                text(desc)
                    .font(rune::TextStyle::new(11.0, 400.0).lh(13.0))
                    .color(fg),
            );
        }

        let mut out = self.acts.apply(btn, !self.disabled);
        let badge_bg = self.badge_color.unwrap_or(theme.error.base);
        if self.badge_dot {
            let dot = el()
                .key(format!("{}-badge-dot", self.key.as_deref().unwrap_or("fb")))
                .w(8.0)
                .h(8.0)
                .radius(4.0)
                .fill(badge_bg)
                .border(1.0, theme.color_bg_container)
                .pin(None, Some(-1.0), Some(-1.0), None);
            out = el().w_fit().h_fit().child(out).child(dot);
        } else if let Some(count) = self.badge_count {
            let badge_txt = if count > self.badge_overflow {
                format!("{}+", self.badge_overflow)
            } else {
                count.to_string()
            };
            let dot = el()
                .key(format!("{}-badge", self.key.as_deref().unwrap_or("fb")))
                .px(5.0)
                .h(18.0)
                .min_w(18.0)
                .radius(9.0)
                .fill(badge_bg)
                .border(1.0, theme.color_bg_container)
                .center()
                .pin(None, Some(-4.0), Some(-4.0), None)
                .child(
                    text(badge_txt)
                        .font(rune::TextStyle::new(11.0, 500.0).lh(14.0))
                        .color(theme.color_text_light_solid),
                );
            out = el().w_fit().h_fit().child(out).child(dot);
        }
        if let (Some(r), Some(b)) = (self.right, self.bottom) {
            out = out.pin(None, None, Some(r), Some(b));
        }
        out
    }
}

impl Default for FloatButton {
    fn default() -> Self {
        Self::new()
    }
}

/// Collapsible stack (or static grouped container) of `FloatButton` items.
pub struct FloatButtonGroup {
    key: String,
    open: Option<bool>,
    static_group: bool,
    shape: FloatButtonShape,
    button_type: FloatButtonType,
    placement: FloatButtonPlacement,
    right: Option<f32>,
    bottom: Option<f32>,
    items: Vec<El>,
    trigger_icon: IconSource,
    close_icon: IconSource,
    on_toggle: Option<rune::TxHandler>,
}

impl FloatButtonGroup {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            open: None,
            static_group: false,
            shape: FloatButtonShape::Circle,
            button_type: FloatButtonType::Primary,
            placement: FloatButtonPlacement::Top,
            right: None,
            bottom: None,
            items: Vec::new(),
            trigger_icon: (&crate::icons::MORE).into(),
            close_icon: (&crate::icons::CLOSE).into(),
            on_toggle: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Renders a static grouped pill of float buttons without a menu trigger (matching `<FloatButton.Group>`).
    pub fn static_group(mut self, is_static: bool) -> Self {
        self.static_group = is_static;
        self
    }

    pub fn shape(mut self, shape: FloatButtonShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn button_type(mut self, ty: FloatButtonType) -> Self {
        self.button_type = ty;
        self
    }

    /// Direction in which menu items expand (`Top`, `Right`, `Bottom`, `Left`).
    pub fn placement(mut self, placement: FloatButtonPlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn pinned(mut self, right: f32, bottom: f32) -> Self {
        self.right = Some(right);
        self.bottom = Some(bottom);
        self
    }

    pub fn trigger_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.trigger_icon = icon.into();
        self
    }

    pub fn close_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.close_icon = icon.into();
        self
    }

    pub fn item(mut self, el: El) -> Self {
        self.items.push(el);
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(rune::TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        if self.static_group {
            let radius = match self.shape {
                FloatButtonShape::Circle => 20.0,
                FloatButtonShape::Square => theme.border_radius_lg,
            };
            let mut pill = col()
                .key(self.key.clone())
                .w_fit()
                .gap(if self.shape == FloatButtonShape::Circle { 10.0 } else { 0.0 })
                .items_center();
            if self.shape == FloatButtonShape::Square {
                pill = pill
                    .radius(radius)
                    .fill(theme.color_bg_elevated)
                    .border(1.0, theme.color_border_secondary)
                    .border_layout()
                    .clip_soft(0.0);
                pill = theme.apply_shadow(pill, &theme.box_shadow_secondary);
                let len = self.items.len();
                for (i, item) in self.items.into_iter().enumerate() {
                    pill = pill.child(item);
                    if i + 1 < len {
                        pill = pill.child(el().w(24.0).h(1.0).fill(theme.color_split));
                    }
                }
            } else {
                pill = pill.children(self.items);
            }
            if let (Some(r), Some(b)) = (self.right, self.bottom) {
                pill = pill.pin(None, None, Some(r), Some(b));
            }
            return pill;
        }

        let is_open = if let Some(controlled_val) = self.open {
            cx.store()
                .set(cx.scope(), &self.key, FloatGroupOpenState(controlled_val));
            controlled_val
        } else {
            cx.store()
                .get::<FloatGroupOpenState>(cx.scope(), &self.key)
                .is_some_and(|st| st.0)
        };

        let mut trigger = FloatButton::new()
            .key(format!("{}/trigger", self.key))
            .shape(self.shape)
            .button_type(self.button_type)
            .icon(if is_open {
                self.close_icon
            } else {
                self.trigger_icon
            });

        let store = cx.store().clone();
        let scope = cx.scope().to_owned();
        let key_for_toggle = self.key.clone();
        let controlled = self.open.is_some();
        let user_toggle = self.on_toggle;
        let toggle_handler = rune::TxHandler::from_erased(move |s, tx| {
            if !controlled {
                store.update(&scope, &key_for_toggle, FloatGroupOpenState::default, |st| {
                    st.0 = !st.0;
                });
            }
            if let Some(h) = &user_toggle {
                h.call(s, tx);
            }
        });
        trigger = FloatButton {
            acts: {
                let mut a = Acts::new();
                a.press_handler(toggle_handler);
                a
            },
            ..trigger
        };
        let trigger_el = trigger.build(cx);

        let mut stack = match self.placement {
            FloatButtonPlacement::Top => {
                let mut c = col().key(self.key.clone()).gap(10.0).items_center();
                if is_open {
                    c = c.children(self.items);
                }
                c.child(trigger_el)
            }
            FloatButtonPlacement::Bottom => {
                let mut c = col()
                    .key(self.key.clone())
                    .gap(10.0)
                    .items_center()
                    .child(trigger_el);
                if is_open {
                    c = c.children(self.items);
                }
                c
            }
            FloatButtonPlacement::Left => {
                let mut r = row().key(self.key.clone()).gap(10.0).center_y();
                if is_open {
                    r = r.children(self.items);
                }
                r.child(trigger_el)
            }
            FloatButtonPlacement::Right => {
                let mut r = row()
                    .key(self.key.clone())
                    .gap(10.0)
                    .center_y()
                    .child(trigger_el);
                if is_open {
                    r = r.children(self.items);
                }
                r
            }
        };

        if let (Some(r), Some(b)) = (self.right, self.bottom) {
            stack = stack.pin(None, None, Some(r), Some(b));
        }
        stack
    }
}
