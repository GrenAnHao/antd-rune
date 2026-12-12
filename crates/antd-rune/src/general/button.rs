//! Ant Design `Button` and `ButtonGroup` (`General`).

use rune::{Color, Curve, Cursor, Easing, El, Shadow, TxHandler, row, text};

use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, PresetColor, hex, rgba};

/// Classic Ant Design `type` prop (`default`, `primary`, `dashed`, `text`, `link`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonType {
    #[default]
    Default,
    Primary,
    Dashed,
    Text,
    Link,
}

/// Ant Design v5/v6 `variant` prop (`solid`, `outlined`, `dashed`, `filled`, `text`, `link`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ButtonVariant {
    Solid,
    Outlined,
    Dashed,
    Filled,
    Text,
    Link,
}

/// Ant Design v5/v6 semantic `color` prop (`default`, `primary`, `danger`, or preset colors).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonColor {
    #[default]
    Default,
    Primary,
    Danger,
    Preset(PresetColor),
}

/// Button corner silhouette (`default`, `circle`, `round`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonShape {
    #[default]
    Default,
    Circle,
    Round,
}

/// Ant Design `Button` builder.
pub struct Button {
    key: Option<String>,
    label: Option<String>,
    button_type: ButtonType,
    variant: Option<ButtonVariant>,
    color: Option<ButtonColor>,
    shape: ButtonShape,
    size: Option<ComponentSize>,
    danger: bool,
    ghost: bool,
    loading: bool,
    disabled: bool,
    block: bool,
    default_button: bool,
    icon: Option<&'static rune::Icon>,
    icon_end: bool,
    tooltip: Option<String>,
    corners_override: Option<[f32; 4]>,
    border_sides_override: Option<[f32; 4]>,
    gradient: Option<(f32, Vec<(f32, Color)>)>,
    wave: bool,
    press_handlers: Vec<TxHandler>,
}

impl Button {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            key: None,
            label: Some(label.into()),
            button_type: ButtonType::Default,
            variant: None,
            color: None,
            shape: ButtonShape::Default,
            size: None,
            danger: false,
            ghost: false,
            loading: false,
            disabled: false,
            block: false,
            default_button: false,
            icon: None,
            icon_end: false,
            tooltip: None,
            corners_override: None,
            border_sides_override: None,
            gradient: None,
            wave: true,
            press_handlers: Vec::new(),
        }
    }

    pub fn icon_only(icon: &'static rune::Icon) -> Self {
        Self {
            key: None,
            label: None,
            button_type: ButtonType::Default,
            variant: None,
            color: None,
            shape: ButtonShape::Default,
            size: None,
            danger: false,
            ghost: false,
            loading: false,
            disabled: false,
            block: false,
            default_button: false,
            icon: Some(icon),
            icon_end: false,
            tooltip: None,
            corners_override: None,
            border_sides_override: None,
            gradient: None,
            wave: true,
            press_handlers: Vec::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn button_type(mut self, ty: ButtonType) -> Self {
        self.button_type = ty;
        self
    }

    pub fn primary(mut self) -> Self {
        self.button_type = ButtonType::Primary;
        self
    }

    pub fn dashed(mut self) -> Self {
        self.button_type = ButtonType::Dashed;
        self
    }

    pub fn text_btn(mut self) -> Self {
        self.button_type = ButtonType::Text;
        self
    }

    pub fn link_btn(mut self) -> Self {
        self.button_type = ButtonType::Link;
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = Some(variant);
        self
    }

    pub fn color(mut self, color: ButtonColor) -> Self {
        self.color = Some(color);
        self
    }

    pub fn preset(mut self, preset: PresetColor) -> Self {
        self.color = Some(ButtonColor::Preset(preset));
        self
    }

    pub fn corners(mut self, corners: [f32; 4]) -> Self {
        self.corners_override = Some(corners);
        self
    }

    pub fn border_sides(mut self, sides: [f32; 4]) -> Self {
        self.border_sides_override = Some(sides);
        self
    }

    pub fn shape(mut self, shape: ButtonShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    pub fn ghost(mut self, ghost: bool) -> Self {
        self.ghost = ghost;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn block(mut self, block: bool) -> Self {
        self.block = block;
        self
    }

    pub fn default_button(mut self, is_default: bool) -> Self {
        self.default_button = is_default;
        self
    }

    pub fn icon(mut self, icon: &'static rune::Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn icon_end(mut self, end: bool) -> Self {
        self.icon_end = end;
        self
    }

    pub fn tooltip(mut self, tip: impl Into<String>) -> Self {
        self.tooltip = Some(tip.into());
        self
    }

    /// Enables or disables the official Ant Design click wave pulse halo (default `true`).
    pub fn wave(mut self, enabled: bool) -> Self {
        self.wave = enabled;
        self
    }

    /// Applies a CSS-angle linear gradient background (`0deg` bottom->top, `135deg` top-left->bottom-right)
    /// matching official Ant Design `linear-gradient.tsx`, fading smoothly into hover/active colors.
    pub fn gradient(mut self, angle_deg: f32, from: Color, to: Color) -> Self {
        self.gradient = Some((angle_deg, vec![(0.0, from), (1.0, to)]));
        self
    }

    /// Applies a multi-stop CSS-angle linear gradient background (`stops` in `0.0..=1.0`).
    pub fn gradient_stops(mut self, angle_deg: f32, stops: impl Into<Vec<(f32, Color)>>) -> Self {
        self.gradient = Some((angle_deg, stops.into()));
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press_handlers.push(TxHandler::new(move |s: &mut S, _| f(s)));
        self
    }

    pub fn on_press_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut rune::Tx) + 'static) -> Self {
        self.press_handlers.push(TxHandler::new(f));
        self
    }

    pub fn on_press_handler(mut self, handler: rune::TxHandler) -> Self {
        self.press_handlers.push(handler);
        self
    }

    /// Builds the button using the given `AntTheme`.
    pub fn build(self, theme: &AntTheme) -> El {
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let mut font = theme.size_font(size);
        font.weight = theme.components.button_font_weight;
        let radius = match self.shape {
            ButtonShape::Default => match size {
                ComponentSize::Small => theme.border_radius_sm,
                ComponentSize::Middle => theme.border_radius,
                ComponentSize::Large => theme.border_radius_lg,
            },
            ButtonShape::Circle | ButtonShape::Round => h * 0.5,
        };

        let variant = self.variant.unwrap_or(match self.button_type {
            ButtonType::Default => ButtonVariant::Outlined,
            ButtonType::Primary => ButtonVariant::Solid,
            ButtonType::Dashed => ButtonVariant::Dashed,
            ButtonType::Text => ButtonVariant::Text,
            ButtonType::Link => ButtonVariant::Link,
        });

        let color_kind = self.color.unwrap_or(if self.danger {
            ButtonColor::Danger
        } else if self.button_type == ButtonType::Primary || self.button_type == ButtonType::Link {
            ButtonColor::Primary
        } else {
            ButtonColor::Default
        });

        let ramp = match color_kind {
            ButtonColor::Default => None,
            ButtonColor::Primary => Some(theme.primary),
            ButtonColor::Danger => Some(theme.error),
            ButtonColor::Preset(p) => Some(theme.preset(p)),
        };

        let disabled = self.disabled;
        let interactive = !disabled && !self.loading;

        struct StyleTokens {
            bg: Color,
            hover_bg: Color,
            active_bg: Color,
            fg: Color,
            hover_fg: Color,
            active_fg: Color,
            border: Option<Color>,
            hover_border: Option<Color>,
            active_border: Option<Color>,
            shadow: Option<Shadow>,
            wave_color: Option<Color>,
        }

        let tokens = if disabled {
            let has_bg = matches!(
                variant,
                ButtonVariant::Solid | ButtonVariant::Outlined | ButtonVariant::Dashed | ButtonVariant::Filled
            ) && !self.ghost;
            StyleTokens {
                bg: if has_bg { theme.color_bg_container_disabled } else { Color::TRANSPARENT },
                hover_bg: if has_bg { theme.color_bg_container_disabled } else { Color::TRANSPARENT },
                active_bg: if has_bg { theme.color_bg_container_disabled } else { Color::TRANSPARENT },
                fg: theme.color_text_disabled,
                hover_fg: theme.color_text_disabled,
                active_fg: theme.color_text_disabled,
                border: matches!(variant, ButtonVariant::Outlined | ButtonVariant::Dashed)
                    .then_some(theme.color_border),
                hover_border: None,
                active_border: None,
                shadow: None,
                wave_color: None,
            }
        } else if self.ghost {
            let base_c = ramp.map(|r| r.base).unwrap_or(theme.color_text_light_solid);
            let hover_c = ramp.map(|r| r.hover).unwrap_or(theme.primary.hover);
            let active_c = ramp.map(|r| r.active).unwrap_or(theme.primary.active);
            let has_wave = !matches!(variant, ButtonVariant::Text | ButtonVariant::Link);
            StyleTokens {
                bg: Color::TRANSPARENT,
                hover_bg: Color::TRANSPARENT,
                active_bg: Color::TRANSPARENT,
                fg: base_c,
                hover_fg: hover_c,
                active_fg: active_c,
                border: matches!(variant, ButtonVariant::Solid | ButtonVariant::Outlined | ButtonVariant::Dashed)
                    .then_some(base_c),
                hover_border: Some(hover_c),
                active_border: Some(active_c),
                shadow: None,
                wave_color: has_wave.then(|| ramp.map(|r| r.base).unwrap_or(theme.primary.base)),
            }
        } else {
            match (variant, ramp) {
                (ButtonVariant::Solid, Some(r)) => {
                    let fg = if color_kind == ButtonColor::Primary {
                        theme.components.button_primary_color
                    } else {
                        theme.color_text_light_solid
                    };
                    StyleTokens {
                        bg: r.base,
                        hover_bg: r.hover,
                        active_bg: r.active,
                        fg,
                        hover_fg: fg,
                        active_fg: fg,
                        border: None,
                        hover_border: None,
                        active_border: None,
                        shadow: Some(Shadow {
                            y: 2.0,
                            blur: 0.0,
                            color: r.base.alpha(0.12),
                            ..Shadow::default()
                        }),
                        wave_color: Some(r.base),
                    }
                }
                (ButtonVariant::Solid, None) => {
                    let (bg, hover_bg, active_bg, fg) = if theme.dark {
                        (
                            hex(0xFFFFFF),
                            rgba(255, 255, 255, 0.75),
                            rgba(255, 255, 255, 0.95),
                            hex(0x000000),
                        )
                    } else {
                        (
                            hex(0x000000),
                            rgba(0, 0, 0, 0.75),
                            rgba(0, 0, 0, 0.95),
                            hex(0xFFFFFF),
                        )
                    };
                    StyleTokens {
                        bg,
                        hover_bg,
                        active_bg,
                        fg,
                        hover_fg: fg,
                        active_fg: fg,
                        border: None,
                        hover_border: None,
                        active_border: None,
                        shadow: None,
                        wave_color: Some(bg),
                    }
                }
                (ButtonVariant::Outlined | ButtonVariant::Dashed, None) => StyleTokens {
                    bg: theme.color_bg_container,
                    hover_bg: theme.color_bg_container,
                    active_bg: theme.color_bg_container,
                    fg: theme.color_text,
                    hover_fg: theme.primary.hover,
                    active_fg: theme.primary.active,
                    border: Some(theme.color_border),
                    hover_border: Some(theme.primary.hover),
                    active_border: Some(theme.primary.active),
                    shadow: Some(Shadow {
                        y: 2.0,
                        blur: 0.0,
                        color: rune::Color::BLACK.alpha(if theme.dark { 0.16 } else { 0.02 }),
                        ..Shadow::default()
                    }),
                    wave_color: Some(theme.primary.base),
                },
                (ButtonVariant::Outlined | ButtonVariant::Dashed, Some(r)) => StyleTokens {
                    bg: theme.color_bg_container,
                    hover_bg: theme.color_bg_container,
                    active_bg: theme.color_bg_container,
                    fg: r.base,
                    hover_fg: r.hover,
                    active_fg: r.active,
                    border: Some(r.base),
                    hover_border: Some(r.hover),
                    active_border: Some(r.active),
                    shadow: None,
                    wave_color: Some(r.base),
                },
                (ButtonVariant::Filled, None) => StyleTokens {
                    bg: theme.color_fill_tertiary,
                    hover_bg: theme.color_fill_secondary,
                    active_bg: theme.color_fill,
                    fg: theme.color_text,
                    hover_fg: theme.color_text,
                    active_fg: theme.color_text,
                    border: None,
                    hover_border: None,
                    active_border: None,
                    shadow: None,
                    wave_color: Some(theme.color_text_tertiary),
                },
                (ButtonVariant::Filled, Some(r)) => StyleTokens {
                    bg: r.bg,
                    hover_bg: r.bg_hover,
                    active_bg: r.border,
                    fg: r.base,
                    hover_fg: r.base,
                    active_fg: r.base,
                    border: None,
                    hover_border: None,
                    active_border: None,
                    shadow: None,
                    wave_color: Some(r.base),
                },
                (ButtonVariant::Text, None) => StyleTokens {
                    bg: Color::TRANSPARENT,
                    hover_bg: theme.color_fill_secondary,
                    active_bg: theme.color_fill,
                    fg: theme.color_text,
                    hover_fg: theme.color_text,
                    active_fg: theme.color_text,
                    border: None,
                    hover_border: None,
                    active_border: None,
                    shadow: None,
                    wave_color: None,
                },
                (ButtonVariant::Text, Some(r)) => StyleTokens {
                    bg: Color::TRANSPARENT,
                    hover_bg: r.bg,
                    active_bg: r.border,
                    fg: r.base,
                    hover_fg: r.hover,
                    active_fg: r.active,
                    border: None,
                    hover_border: None,
                    active_border: None,
                    shadow: None,
                    wave_color: None,
                },
                (ButtonVariant::Link, None) => StyleTokens {
                    bg: Color::TRANSPARENT,
                    hover_bg: Color::TRANSPARENT,
                    active_bg: Color::TRANSPARENT,
                    fg: theme.color_text,
                    hover_fg: theme.primary.hover,
                    active_fg: theme.primary.active,
                    border: None,
                    hover_border: None,
                    active_border: None,
                    shadow: None,
                    wave_color: None,
                },
                (ButtonVariant::Link, Some(r)) => StyleTokens {
                    bg: Color::TRANSPARENT,
                    hover_bg: Color::TRANSPARENT,
                    active_bg: Color::TRANSPARENT,
                    fg: r.base,
                    hover_fg: r.hover,
                    active_fg: r.active,
                    border: None,
                    hover_border: None,
                    active_border: None,
                    shadow: None,
                    wave_color: None,
                },
            }
        };

        let resolved_corners = self.corners_override.unwrap_or([radius; 4]);
        let wave_key = self.key.clone().unwrap_or_else(|| {
            format!(
                "btn:{}:{:?}:{:?}:{:?}:{:?}:{}:{}:{}:{}",
                self.label.as_deref().unwrap_or(""),
                variant,
                color_kind,
                size,
                self.shape,
                self.ghost,
                self.block,
                self.icon_end,
                self.icon.map_or("", |ic| ic.name)
            )
        });
        let wave_enabled = interactive && self.wave && tokens.wave_color.is_some();

        let icon_only = self.label.as_ref().is_none_or(|s| s.trim().is_empty());
        let mut container = row()
            .role("button")
            .h(h)
            .center()
            .gap(8.0)
            .fill(tokens.bg)
            .focusable(interactive)
            .press_on_return();
        if let Some(corners) = self.corners_override {
            container = container.corners(corners);
        } else {
            container = container.radius(radius);
        }

        if self.shape == ButtonShape::Circle || icon_only {
            container = container.w(h);
        } else {
            let pad_x = match size {
                ComponentSize::Small => 7.0,
                ComponentSize::Middle | ComponentSize::Large => 15.0,
            };
            container = container.px(pad_x);
        }

        if self.block {
            container = container.w_full();
        }
        if let Some(key) = self.key {
            container = container.key(key);
        }
        if self.default_button && interactive {
            container = container.default_button();
        }
        if let Some(tip) = &self.tooltip {
            container = container.help(tip.clone());
        }

        if let Some(border_c) = tokens.border {
            if let Some(sides) = self.border_sides_override {
                container = container.border_sides(sides, border_c).border_layout();
            } else {
                container = container.border(1.0, border_c).border_layout();
            }
            if variant == ButtonVariant::Dashed {
                container = container.border_dash(4.0, 3.0);
            }
            if interactive {
                if let Some(hb) = tokens.hover_border {
                    container = container.hover_border(hb);
                }
                if let Some(ab) = tokens.active_border {
                    container = container.press_border(ab);
                }
            }
        }
        let has_gradient = !disabled && !self.ghost && self.gradient.is_some();
        if let Some((angle_deg, stops)) = self.gradient.filter(|_| !disabled && !self.ghost) {
            container = container.linear_gradient(angle_deg.to_radians(), &stops);
        }
        if let Some(shadow) = tokens.shadow {
            container = container.box_shadow(shadow);
        }
        if interactive {
            container = container
                .hover_group_pointer()
                .hover_fill(tokens.hover_bg)
                .press_fill(tokens.active_bg)
                .cursor(Cursor::Pointer)
                .focus_ring(3.0, 1.0, theme.primary.border);
            if tokens.active_fg != tokens.fg {
                container = container.press_color(tokens.active_fg);
            }
            if theme.motion {
                // Gradient buttons cross-fade over `motionDurationSlow` (0.3s) per `linear-gradient.tsx`.
                let hover_dur = if has_gradient { 0.30 } else { 0.18 };
                let ease = Curve::tween(hover_dur, Easing::cubic(0.645, 0.045, 0.355, 1.0));
                let down = Curve::tween(0.08, Easing::EASE_OUT);
                container = container.hover_motion(ease, ease).press_motion(down, ease);
            }
        } else {
            container = container.cursor(if self.loading { Cursor::Default } else { Cursor::NotAllowed });
            if self.loading {
                container = container.opacity(0.65);
            }
        }

        if let Some(label_text) = self.label.as_deref().filter(|s| !s.trim().is_empty()) {
            container = container.label(label_text.to_owned());
        } else if let Some(tip) = self.tooltip.as_deref().filter(|s| !s.trim().is_empty()) {
            container = container.label(tip.to_owned());
        } else if let Some(ic) = self.icon {
            container = container.label(ic.name);
        } else {
            container = container.label("Button");
        }

        let icon_size = match size {
            ComponentSize::Small => 14.0,
            ComponentSize::Middle => 14.0,
            ComponentSize::Large => 16.0,
        };

        let hover_tint = (interactive && tokens.hover_fg != tokens.fg).then_some(tokens.hover_fg);

        let icon_el = if self.loading {
            Some(
                AntIcon::new(&crate::icons::LOADING)
                    .size(icon_size)
                    .color(tokens.fg)
                    .spin(true)
                    .build(theme),
            )
        } else {
            self.icon.map(|ic| {
                let mut builder = AntIcon::new(ic).size(icon_size).color(tokens.fg);
                if let Some(hc) = hover_tint {
                    builder = builder.group_color(hc);
                }
                builder.build(theme)
            })
        };

        let text_el = self.label.filter(|s| !s.is_empty()).map(|s| {
            let mut t = text(s).font(font).color(tokens.fg);
            if let Some(hc) = hover_tint {
                t = t.group_color(hc);
            }
            t
        });

        match (icon_el, text_el, self.icon_end) {
            (Some(ic), Some(tx), false) => container = container.child(ic).child(tx),
            (Some(ic), Some(tx), true) => container = container.child(tx).child(ic),
            (Some(ic), None, _) => container = container.child(ic),
            (None, Some(tx), _) => container = container.child(tx),
            (None, None, _) => {}
        }

        let border_sides = if tokens.border.is_some() {
            self.border_sides_override.unwrap_or([1.0; 4])
        } else {
            [0.0; 4]
        };
        if wave_enabled
            && let Some(wc) = tokens.wave_color
            && let Some(wave_el) = crate::wave::overlay(
                &wave_key,
                wc,
                resolved_corners,
                border_sides,
                theme.dark,
                theme.motion,
            )
        {
            container = container.child(wave_el);
        }

        if disabled {
            container = container.disabled(true);
        }
        if interactive {
            let handlers = self.press_handlers;
            if wave_enabled {
                container = container.on_press(TxHandler::from_erased(move |mut s, tx| {
                    crate::wave::trigger(&wave_key);
                    for h in &handlers {
                        h.call(s.reborrow(), tx);
                    }
                }));
            } else if !handlers.is_empty() {
                container = container.on_press(TxHandler::from_erased(move |mut s, tx| {
                    for h in &handlers {
                        h.call(s.reborrow(), tx);
                    }
                }));
            } else {
                // Keep `:active` press visuals responsive even on showcase buttons without user callbacks.
                container = container.on_press(TxHandler::any(|tx| tx.live_only()));
            }
        }
        container
    }
}

/// Joins buttons flush into a compact segmented toolbar group.
pub struct ButtonGroup {
    key: Option<String>,
    children: Vec<El>,
}

impl ButtonGroup {
    pub fn new() -> Self {
        Self {
            key: None,
            children: Vec::new(),
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn build(self, _theme: &AntTheme) -> El {
        let mut r = row().gap(0.0).center_y();
        if let Some(key) = self.key {
            r = r.key(key);
        }
        r.children(self.children)
    }
}

impl Default for ButtonGroup {
    fn default() -> Self {
        Self::new()
    }
}
