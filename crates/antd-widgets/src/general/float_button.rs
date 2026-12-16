//! Ant Design `FloatButton` and `FloatButtonGroup` (`General`) with 1:1 `draggable` + Escape
//! rollback, `CircularArc` progress ring, `FloatGroupTrigger` (`Click` / `Hover`), animated
//! expand/collapse motion, `BackTop` visibility height, and `FloatButtonPart` overrides.

use rune::{Color, Cursor, Drag, El, Phase, Transition, Tx, col, el, row, text};
use rune_headless::Acts;

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::{IconSource, PartModifiers};
use crate::theme::{AntTheme, AntThemeExt};

/// Semantic sub-part keys for customizing `FloatButton` and `FloatButtonGroup`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FloatButtonPart {
    Root,
    Body,
    Icon,
    Description,
    Badge,
    Progress,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct FloatGroupOpenState(bool);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct FloatDragPos {
    x: f32,
    y: f32,
    dragging: bool,
}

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

/// Activation mode for [`FloatButtonGroup`] menu expansion (`Click` or `Hover`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FloatGroupTrigger {
    #[default]
    Click,
    Hover,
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
    draggable: bool,
    progress: Option<f32>,
    visibility_height: Option<f32>,
    scroll_offset: Option<f32>,
    right: Option<f32>,
    bottom: Option<f32>,
    acts: Acts,
    parts: PartModifiers<FloatButtonPart>,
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
            draggable: false,
            progress: None,
            visibility_height: None,
            scroll_offset: None,
            right: None,
            bottom: None,
            acts: Acts::new(),
            parts: PartModifiers::new(),
        }
    }

    /// Convenience helper matching Ant Design `<FloatButton.BackTop />`.
    pub fn back_top() -> Self {
        Self::new()
            .icon(&crate::icons::VERTICAL_ALIGN_TOP)
            .tooltip("Back to top")
    }

    pub fn key(mut self, key: impl Into<String>) -> Self { self.key = Some(key.into()); self }
    pub fn button_type(mut self, ty: FloatButtonType) -> Self { self.button_type = ty; self }
    pub fn primary(mut self) -> Self { self.button_type = FloatButtonType::Primary; self }
    pub fn shape(mut self, shape: FloatButtonShape) -> Self { self.shape = shape; self }
    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self { self.icon = Some(icon.into()); self }
    pub fn description(mut self, desc: impl Into<String>) -> Self { self.description = Some(desc.into()); self }
    pub fn content(mut self, text: impl Into<String>) -> Self { self.description = Some(text.into()); self }
    pub fn tooltip(mut self, tip: impl Into<String>) -> Self { self.tooltip = Some(tip.into()); self }

    pub fn badge(mut self, count: u32) -> Self {
        self.badge_count = Some(count);
        self.badge_dot = false;
        self
    }

    pub fn badge_dot(mut self, dot: bool) -> Self { self.badge_dot = dot; self }
    pub fn badge_overflow(mut self, max: u32) -> Self { self.badge_overflow = max; self }
    pub fn badge_color(mut self, color: Color) -> Self { self.badge_color = Some(color); self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn flat(mut self, flat: bool) -> Self { self.flat = flat; self }

    /// Enables 1:1 pointer dragging with Escape cancellation rollback (`float-button/demo/draggable.tsx`).
    pub fn draggable(mut self, draggable: bool) -> Self { self.draggable = draggable; self }

    /// Renders a scroll-progress ring perimeter on `BackTop` (`0.0..=1.0`, Ant Design v6.6 `showProgress`).
    pub fn progress(mut self, ratio: f32) -> Self { self.progress = Some(ratio.clamp(0.0, 1.0)); self }

    /// Scroll threshold above which `BackTop` renders (`float-button/demo/back-top.tsx`, default `400.0`).
    pub fn visibility_height(mut self, px: f32) -> Self { self.visibility_height = Some(px.max(0.0)); self }

    /// Supplies current scroll offset so `BackTop` hides when `offset < visibility_height`.
    pub fn scroll_offset(mut self, offset: f32) -> Self { self.scroll_offset = Some(offset.max(0.0)); self }

    pub fn pinned(mut self, right: f32, bottom: f32) -> Self { self.right = Some(right); self.bottom = Some(bottom); self }
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self { self.acts.press(f); self }
    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self { self.acts.press_tx(f); self }
    pub fn parts(mut self, parts: PartModifiers<FloatButtonPart>) -> Self { self.parts = parts; self }
    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self { self.parts.push_root(f); self }
    pub fn map_part(mut self, part: FloatButtonPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        if let (Some(vis_h), Some(cur_off)) = (self.visibility_height, self.scroll_offset) {
            if cur_off < vis_h {
                return el().w(0.0).h(0.0);
            }
        }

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

        let drag_key = self.key.clone().unwrap_or_else(|| "float-button".to_owned());
        let drag_pos = if self.draggable {
            store
                .get::<FloatDragPos>(scope, &drag_key)
                .unwrap_or_default()
        } else {
            FloatDragPos::default()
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
                .cursor(if self.draggable {
                    if drag_pos.dragging { Cursor::Grabbing } else { Cursor::Grab }
                } else {
                    Cursor::Pointer
                })
                .focus_ring(3.0, 1.0, theme.primary.border);
        } else {
            btn = btn.disabled(true).cursor(Cursor::NotAllowed);
        }
        if !self.flat {
            btn = theme.apply_shadow(btn, &theme.box_shadow_secondary);
        }

        if let Some(ratio) = self.progress {
            if self.shape == FloatButtonShape::Circle {
                let arc = antd_primitives::circular_arc::build_circular_arc(
                    antd_primitives::circular_arc::CircularArcSpec {
                        size,
                        stroke_width: 2.0,
                        start_rad: -std::f32::consts::FRAC_PI_2,
                        sweep_rad: std::f32::consts::TAU,
                        frac: ratio,
                        success_frac: None,
                        cap: antd_primitives::circular_arc::ArcCap::Round,
                        steps: None,
                        trail_color: theme.color_border_secondary,
                        active_color: theme.primary.base,
                        success_color: theme.success.base,
                        gradient_stops: None,
                    },
                )
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0));
                btn = btn.child(self.parts.apply_part(FloatButtonPart::Progress, arc, theme));
            } else {
                let ring_c = if ratio > 0.01 {
                    theme.primary.base
                } else {
                    theme.color_border_secondary
                };
                btn = btn.border(2.0, ring_c);
            }
        } else if !self.flat && self.shape == FloatButtonShape::Square && self.disabled {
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
        let tooltip_text = self
            .tooltip
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(str::to_owned);
        if let Some(tip) = tooltip_text.as_deref() {
            btn = btn.label(tip.to_owned());
        } else if let Some(desc) = self.description.as_deref().filter(|s| !s.trim().is_empty()) {
            btn = btn.label(desc.to_owned());
        } else {
            btn = btn.label(ic_name);
        }

        if let Some(custom_ic) = self.icon {
            let ic_el = AntIcon::new(custom_ic).size(18.0).color(fg).build(cx);
            btn = btn.child(self.parts.apply_part(FloatButtonPart::Icon, ic_el, theme));
        } else if self.description.is_none() {
            let ic_el = AntIcon::new(default_ic).size(18.0).color(fg).build(cx);
            btn = btn.child(self.parts.apply_part(FloatButtonPart::Icon, ic_el, theme));
        }
        if let Some(desc) = self.description {
            let desc_el = text(desc)
                .font(rune::TextStyle::new(11.0, 400.0).lh(13.0))
                .color(fg);
            btn = btn.child(self.parts.apply_part(FloatButtonPart::Description, desc_el, theme));
        }

        let btn = self.parts.apply_part(FloatButtonPart::Body, btn, theme);
        let mut out = self.acts.apply(btn, !self.disabled);
        let badge_bg = self.badge_color.unwrap_or(theme.error.base);
        if self.badge_dot {
            let dot_inset = if self.shape == FloatButtonShape::Circle { 2.0 } else { 1.0 };
            let dot_inner = el().w(6.0).h(6.0).radius(3.0).fill(badge_bg);
            let dot = el()
                .key(format!("{drag_key}-badge-dot"))
                .w(8.0)
                .h(8.0)
                .radius(4.0)
                .fill(theme.color_bg_container)
                .center()
                .pin(None, Some(dot_inset), Some(dot_inset), None)
                .child(dot_inner);
            out = el()
                .w_fit()
                .h_fit()
                .child(out)
                .child(self.parts.apply_part(FloatButtonPart::Badge, dot, theme));
        } else if let Some(count) = self.badge_count {
            let badge_txt = if count > self.badge_overflow {
                format!("{}+", self.badge_overflow)
            } else {
                count.to_string()
            };
            let badge_pill = el()
                .px(5.0)
                .h(18.0)
                .min_w(18.0)
                .radius(9.0)
                .fill(badge_bg)
                .center()
                .child(
                    text(badge_txt)
                        .font(rune::TextStyle::new(11.0, 500.0).lh(14.0))
                        .color(theme.color_text_light_solid),
                );
            let dot = el()
                .key(format!("{drag_key}-badge"))
                .padding(1.0)
                .radius(10.0)
                .fill(theme.color_bg_container)
                .center()
                .pin(None, Some(0.0), Some(0.0), None)
                .offset(5.0, -5.0)
                .child(badge_pill);
            out = el()
                .w_fit()
                .h_fit()
                .child(out)
                .child(self.parts.apply_part(FloatButtonPart::Badge, dot, theme));
        }

        if let Some(tip) = tooltip_text {
            #[cfg(any(feature = "data-display", feature = "__tooltip"))]
            {
                out = crate::data_display::Tooltip::new(format!("{drag_key}-tip"), tip, out)
                    .placement(crate::types::Placement::Left)
                    .build(cx);
            }
            #[cfg(not(any(feature = "data-display", feature = "__tooltip")))]
            {
                out = out.help(tip);
            }
        }

        if self.draggable && !self.disabled {
            let st_d = store.clone();
            let sc_d = scope.to_owned();
            let k_d = drag_key.clone();
            let cur_x = drag_pos.x;
            let cur_y = drag_pos.y;
            out = out
                .offset(drag_pos.x, drag_pos.y)
                .on_drag_handler(rune::DragHandler::from_erased(move |_, d: &mut Drag, tx: &mut Tx| {
                    match d.phase {
                        Phase::Down => {
                            d.set_data_rect([cur_x, cur_y, 0.0, 0.0]);
                            st_d.update(&sc_d, &k_d, FloatDragPos::default, |p| p.dragging = true);
                        }
                        Phase::Move => {
                            let [sx, sy, _, _] = d.data_rect();
                            tx.instant();
                            st_d.update(&sc_d, &k_d, FloatDragPos::default, |p| {
                                p.x = sx + d.dx;
                                p.y = sy + d.dy;
                            });
                        }
                        Phase::Up => {
                            let [sx, sy, _, _] = d.data_rect();
                            let cancelled = d.cancelled();
                            st_d.update(&sc_d, &k_d, FloatDragPos::default, |p| {
                                if cancelled {
                                    p.x = sx;
                                    p.y = sy;
                                }
                                p.dragging = false;
                            });
                        }
                    }
                }));
        }

        if let (Some(r), Some(b)) = (self.right, self.bottom) {
            out = el().pin(None, None, Some(r), Some(b)).child(out);
        }
        self.parts.apply_root(out, theme)
    }
}

impl Default for FloatButton {
    fn default() -> Self {
        Self::new()
    }
}

/// Collapsible stack (or static grouped container) of `FloatButton` items with smooth motion
/// expand/collapse and `Click` / `Hover` activation.
pub struct FloatButtonGroup {
    key: String,
    open: Option<bool>,
    static_group: bool,
    shape: FloatButtonShape,
    button_type: FloatButtonType,
    placement: FloatButtonPlacement,
    trigger: FloatGroupTrigger,
    right: Option<f32>,
    bottom: Option<f32>,
    items: Vec<El>,
    trigger_icon: IconSource,
    close_icon: IconSource,
    on_toggle: Option<rune::TxHandler>,
    parts: PartModifiers<FloatButtonPart>,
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
            trigger: FloatGroupTrigger::Click,
            right: None,
            bottom: None,
            items: Vec::new(),
            trigger_icon: (&crate::icons::MORE).into(),
            close_icon: (&crate::icons::CLOSE).into(),
            on_toggle: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn open(mut self, open: bool) -> Self { self.open = Some(open); self }
    pub fn static_group(mut self, is_static: bool) -> Self { self.static_group = is_static; self }
    pub fn shape(mut self, shape: FloatButtonShape) -> Self { self.shape = shape; self }
    pub fn button_type(mut self, ty: FloatButtonType) -> Self { self.button_type = ty; self }
    pub fn placement(mut self, placement: FloatButtonPlacement) -> Self { self.placement = placement; self }
    pub fn trigger(mut self, trigger: FloatGroupTrigger) -> Self { self.trigger = trigger; self }
    pub fn pinned(mut self, right: f32, bottom: f32) -> Self { self.right = Some(right); self.bottom = Some(bottom); self }
    pub fn trigger_icon(mut self, icon: impl Into<IconSource>) -> Self { self.trigger_icon = icon.into(); self }
    pub fn close_icon(mut self, icon: impl Into<IconSource>) -> Self { self.close_icon = icon.into(); self }
    pub fn item(mut self, el: El) -> Self { self.items.push(el); self }
    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.on_toggle = Some(rune::TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }
    pub fn parts(mut self, parts: PartModifiers<FloatButtonPart>) -> Self { self.parts = parts; self }
    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self { self.parts.push_root(f); self }
    pub fn map_part(mut self, part: FloatButtonPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f);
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
                .gap(if self.shape == FloatButtonShape::Circle { theme.padding } else { 0.0 })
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
            return self.parts.apply_root(pill, theme);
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
            .icon(if is_open { self.close_icon } else { self.trigger_icon });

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
        if self.trigger == FloatGroupTrigger::Click {
            trigger = FloatButton {
                acts: {
                    let mut a = Acts::new();
                    a.press_handler(toggle_handler);
                    a
                },
                ..trigger
            };
        }
        let trigger_el = trigger.build(cx);

        let (ox, oy) = match self.placement {
            FloatButtonPlacement::Top => (0.0, 12.0),
            FloatButtonPlacement::Bottom => (0.0, -12.0),
            FloatButtonPlacement::Left => (12.0, 0.0),
            FloatButtonPlacement::Right => (-12.0, 0.0),
        };
        let motion_items: Vec<El> = self
            .items
            .into_iter()
            .enumerate()
            .map(|(i, item)| {
                let mut wrapped = el().key(format!("{}/item/{i}", self.key)).w_fit().h_fit().child(item);
                if theme.motion {
                    wrapped = wrapped.transition(
                        Transition::offset(ox, oy)
                            .combined(Transition::scale(0.88))
                            .combined(Transition::opacity()),
                    );
                }
                wrapped
            })
            .collect();

        let item_group = |horizontal: bool| {
            let mut g = if horizontal { row() } else { col() }
                .key(format!("{}/menu", self.key))
                .gap(theme.padding)
                .items_center()
                .children(motion_items);
            if theme.motion {
                g = g.child_exit(
                    Transition::offset(ox, oy)
                        .combined(Transition::scale(0.85))
                        .combined(Transition::opacity()),
                );
            }
            g
        };

        let mut stack = match self.placement {
            FloatButtonPlacement::Top => {
                let mut c = col().key(self.key.clone()).gap(theme.padding).items_center();
                if is_open { c = c.child(item_group(false)); }
                c.child(trigger_el)
            }
            FloatButtonPlacement::Bottom => {
                let mut c = col().key(self.key.clone()).gap(theme.padding).items_center().child(trigger_el);
                if is_open { c = c.child(item_group(false)); }
                c
            }
            FloatButtonPlacement::Left => {
                let mut r = row().key(self.key.clone()).gap(theme.padding).center_y();
                if is_open { r = r.child(item_group(true)); }
                r.child(trigger_el)
            }
            FloatButtonPlacement::Right => {
                let mut r = row().key(self.key.clone()).gap(theme.padding).center_y().child(trigger_el);
                if is_open { r = r.child(item_group(true)); }
                r
            }
        };

        if self.trigger == FloatGroupTrigger::Hover && !controlled {
            let st_h = cx.store().clone();
            let sc_h = cx.scope().to_owned();
            let k_h = self.key.clone();
            stack = stack.on_hover_change_any(move |hovered, _| {
                st_h.set(&sc_h, &k_h, FloatGroupOpenState(hovered));
            });
        }

        if let (Some(r), Some(b)) = (self.right, self.bottom) {
            stack = stack.pin(None, None, Some(r), Some(b));
        }
        self.parts.apply_root(stack, theme)
    }
}
