//! Ant Design `FloatButton` and `FloatButtonGroup` (`General`).

use rune::{Cursor, El, col, el, text};
use rune_headless::Acts;

use crate::icons::AntIcon;
use crate::theme::AntTheme;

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

/// Floating action button anchored to a corner of the viewport or container.
pub struct FloatButton {
    key: Option<String>,
    button_type: FloatButtonType,
    shape: FloatButtonShape,
    icon: Option<&'static rune::Icon>,
    description: Option<String>,
    tooltip: Option<String>,
    badge_count: Option<u32>,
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

    pub fn icon(mut self, icon: &'static rune::Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn tooltip(mut self, tip: impl Into<String>) -> Self {
        self.tooltip = Some(tip.into());
        self
    }

    pub fn badge(mut self, count: u32) -> Self {
        self.badge_count = Some(count);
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

    pub fn build(self, theme: &AntTheme) -> El {
        let size = 40.0;
        let radius = match self.shape {
            FloatButtonShape::Circle => size * 0.5,
            FloatButtonShape::Square => theme.border_radius_lg,
        };
        let (bg, hover_bg, fg) = match self.button_type {
            FloatButtonType::Default => (theme.color_bg_elevated, theme.color_fill_alter, theme.color_text),
            FloatButtonType::Primary => (theme.primary.base, theme.primary.hover, theme.components.button_primary_color),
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
            .hover_fill(hover_bg)
            .cursor(Cursor::Pointer)
            .focusable(true)
            .keyboard_focus_only()
            .press_on_return();
        btn = theme.apply_shadow(btn, &theme.box_shadow_secondary);

        if self.button_type == FloatButtonType::Default {
            btn = btn.border(1.0, theme.color_border_secondary);
        }
        if let Some(key) = &self.key {
            btn = btn.key(key.clone());
        }
        let ic = self.icon.unwrap_or(&crate::icons::PLUS);
        if let Some(tip) = self.tooltip.as_deref().filter(|s| !s.trim().is_empty()) {
            btn = btn.help(tip.to_owned()).label(tip.to_owned());
        } else if let Some(desc) = self.description.as_deref().filter(|s| !s.trim().is_empty()) {
            btn = btn.label(desc.to_owned());
        } else {
            btn = btn.label(ic.name);
        }

        btn = btn.child(AntIcon::new(ic).size(18.0).color(fg).build(theme));
        if let Some(desc) = self.description {
            btn = btn.child(text(desc).font(theme.font_sm().lh(14.0)).color(fg));
        }

        let mut out = self.acts.apply(btn, true);
        if let Some(count) = self.badge_count {
            let dot = el()
                .key(format!("{}-badge", self.key.as_deref().unwrap_or("fb")))
                .px(5.0)
                .h(18.0)
                .min_w(18.0)
                .radius(9.0)
                .fill(theme.error.base)
                .border(1.0, theme.color_bg_container)
                .center()
                .pin(None, Some(-4.0), Some(-4.0), None)
                .child(text(count.to_string()).font(theme.font_sm().lh(14.0)).color(theme.color_text_light_solid));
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

/// Collapsible stack of `FloatButton` items anchored above a trigger `FloatButton`.
pub struct FloatButtonGroup {
    key: String,
    open: bool,
    shape: FloatButtonShape,
    right: Option<f32>,
    bottom: Option<f32>,
    items: Vec<El>,
    trigger_icon: &'static rune::Icon,
    on_toggle: Option<rune::TxHandler>,
}

impl FloatButtonGroup {
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            open: false,
            shape: FloatButtonShape::Circle,
            right: None,
            bottom: None,
            items: Vec::new(),
            trigger_icon: &crate::icons::MORE,
            on_toggle: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn shape(mut self, shape: FloatButtonShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn pinned(mut self, right: f32, bottom: f32) -> Self {
        self.right = Some(right);
        self.bottom = Some(bottom);
        self
    }

    pub fn trigger_icon(mut self, icon: &'static rune::Icon) -> Self {
        self.trigger_icon = icon;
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

    pub fn build(self, theme: &AntTheme) -> El {
        let mut stack = col().key(self.key.clone()).gap(10.0).items_center();
        if self.open {
            for item in self.items {
                stack = stack.child(item);
            }
        }
        let mut trigger = FloatButton::new()
            .key(format!("{}/trigger", self.key))
            .shape(self.shape)
            .primary()
            .icon(if self.open { &crate::icons::CLOSE } else { self.trigger_icon });
        if let Some(h) = self.on_toggle {
            trigger = FloatButton {
                acts: {
                    let mut a = Acts::new();
                    a.press_handler(h);
                    a
                },
                ..trigger
            };
        }
        stack = stack.child(trigger.build(theme));
        if let (Some(r), Some(b)) = (self.right, self.bottom) {
            stack = stack.pin(None, None, Some(r), Some(b));
        }
        stack
    }
}
