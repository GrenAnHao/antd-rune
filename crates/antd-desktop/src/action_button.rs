//! Shared token-styled desktop action button helper built strictly from `antd-tokens` and
//! `antd-primitives` (`FieldChrome`/button token styling, `.role("button")`, `.keyboard_focus_only()`,
//! and `<Wave />` halo) without depending on `antd-widgets`.

use rune::{Color, Curve, Cursor, Easing, El, Shadow, TxHandler, row, text};

use antd_primitives::context::UiCtx;
use antd_primitives::icons::AntIcon;
use antd_primitives::primitives::IconSource;
use antd_primitives::wave;
use antd_tokens::types::ComponentSize;

/// Lightweight Ant Design outlined action button for desktop widget chrome and footers.
pub(crate) struct DesktopActionButton {
    key: Option<String>,
    label: String,
    size: Option<ComponentSize>,
    icon: Option<IconSource>,
    disabled: bool,
    on_press: Option<TxHandler>,
}

impl DesktopActionButton {
    pub(crate) fn new(label: impl Into<String>) -> Self {
        Self {
            key: None,
            label: label.into(),
            size: None,
            icon: None,
            disabled: false,
            on_press: None,
        }
    }

    pub(crate) fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub(crate) fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    pub(crate) fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub(crate) fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(crate) fn on_press_handler(mut self, handler: TxHandler) -> Self {
        self.on_press = Some(handler);
        self
    }

    pub(crate) fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let mut font = theme.size_font(size);
        font.weight = theme.components.button_font_weight;

        let radius = match size {
            ComponentSize::Small => theme.border_radius_sm,
            ComponentSize::Middle => theme.border_radius,
            ComponentSize::Large => theme.border_radius_lg,
        };
        let pad_x = match size {
            ComponentSize::Small => 7.0,
            ComponentSize::Middle | ComponentSize::Large => 15.0,
        };
        let icon_size = match size {
            ComponentSize::Small | ComponentSize::Middle => 14.0,
            ComponentSize::Large => 16.0,
        };

        let interactive = !self.disabled;
        let (bg, fg, border_c) = if self.disabled {
            (
                theme
                    .components
                    .button_default_bg_disabled
                    .unwrap_or(theme.color_bg_container_disabled),
                theme.color_text_disabled,
                theme
                    .components
                    .button_default_border_disabled
                    .unwrap_or(theme.color_border),
            )
        } else {
            (theme.color_bg_container, theme.color_text, theme.color_border)
        };

        let wave_key = self.key.clone().unwrap_or_else(|| {
            format!(
                "desktop-btn:{}:{:?}:{}",
                self.label,
                size,
                self.icon.as_ref().and_then(IconSource::name).unwrap_or("")
            )
        });
        let wave_enabled = interactive && !theme.wave_disabled;

        let mut container = row()
            .role("button")
            .h(h)
            .px(pad_x)
            .center()
            .gap(8.0)
            .radius(radius)
            .fill(bg)
            .border(1.0, border_c)
            .border_layout()
            .focusable(interactive)
            .keyboard_focus_only()
            .press_on_return();

        if let Some(key) = self.key {
            container = container.key(key);
        }
        if !self.label.trim().is_empty() {
            container = container.label(self.label.clone());
        } else if let Some(name) = self.icon.as_ref().and_then(IconSource::name) {
            container = container.label(name);
        } else {
            container = container.label("Button");
        }

        if interactive {
            container = container
                .box_shadow(Shadow {
                    y: 2.0,
                    blur: 0.0,
                    color: Color::BLACK.alpha(if theme.dark { 0.16 } else { 0.02 }),
                    ..Shadow::default()
                })
                .hover_group_pointer()
                .hover_fill(bg)
                .press_fill(bg)
                .hover_border(theme.primary.hover)
                .press_border(theme.primary.active)
                .press_color(theme.primary.active)
                .cursor(Cursor::Pointer)
                .focus_ring(3.0, 1.0, theme.primary.border);
            if theme.motion {
                let ease = Curve::tween(0.18, Easing::cubic(0.645, 0.045, 0.355, 1.0));
                let down = Curve::tween(0.08, Easing::EASE_OUT);
                container = container.hover_motion(ease, ease).press_motion(down, ease);
            }
        } else {
            container = container.cursor(Cursor::NotAllowed).disabled(true);
        }

        if let Some(ic) = self.icon {
            let mut icon_builder = AntIcon::new(ic).size(icon_size).color(fg);
            if interactive {
                icon_builder = icon_builder.group_color(theme.primary.hover);
            }
            container = container.child(icon_builder.build(cx));
        }

        if !self.label.is_empty() {
            let mut lbl = text(self.label).font(font).color(fg);
            if interactive {
                lbl = lbl.group_color(theme.primary.hover);
            }
            container = container.child(lbl);
        }

        if wave_enabled
            && let Some(wave_el) = wave::overlay(cx, &wave_key, theme.primary.base, [radius; 4], [1.0; 4])
        {
            container = container.child(wave_el);
        }

        if interactive {
            let on_press = self.on_press;
            if wave_enabled {
                let store = cx.store().clone();
                let scope = cx.scope().to_owned();
                container = container.on_press(TxHandler::from_erased(move |s, tx| {
                    wave::trigger_scoped(&store, &scope, &wave_key);
                    if let Some(h) = &on_press {
                        h.call(s, tx);
                    }
                }));
            } else if let Some(h) = on_press {
                container = container.on_press(h);
            } else {
                container = container.on_press(TxHandler::any(|tx| tx.live_only()));
            }
        }

        container
    }
}
