//! Ant Design `Radio` and `RadioGroup` (`Data Entry`).

use std::rc::Rc;

use rune::{Cursor, El, Tx, col, el, row, text};
use rune_headless::{Acts, StrHandler};

use super::ChoiceOption;
use crate::context::UiCtx;
use crate::types::ComponentSize;

#[derive(Clone, Copy)]
struct RadioUiState(bool);

#[derive(Clone)]
struct RadioGroupUiState(String);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RadioOptionType {
    #[default]
    Default,
    Button,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RadioButtonStyle {
    #[default]
    Outline,
    Solid,
}

/// Single `Radio` button with uncontrolled fallback.
pub struct Radio {
    key: String,
    label: String,
    checked: bool,
    disabled: bool,
    has_handler: bool,
    acts: Acts,
}

impl Radio {
    pub fn new(key: impl Into<String>, label: impl Into<String>, checked: bool) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            checked,
            disabled: false,
            has_handler: false,
            acts: Acts::new(),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.has_handler = true;
        self.acts.press(f);
        self
    }

    pub(crate) fn on_press_handler(mut self, handler: rune::TxHandler) -> Self {
        self.has_handler = true;
        self.acts.press_handler(handler);
        self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let cur_checked = if self.has_handler {
            self.checked
        } else {
            store
                .get::<RadioUiState>(scope, &self.key)
                .map(|s| s.0)
                .unwrap_or(self.checked)
        };
        let border_c = if self.disabled {
            theme.color_border
        } else if cur_checked {
            theme.primary.base
        } else {
            theme.color_border
        };
        let bg = if self.disabled {
            theme.color_bg_container_disabled
        } else if cur_checked {
            theme.primary.base
        } else {
            theme.color_bg_container
        };

        let dot = if cur_checked && !self.disabled {
            el().w(16.0)
                .h(16.0)
                .radius(8.0)
                .fill(theme.primary.base)
                .group_fill(theme.primary.hover)
                .center()
                .child(el().w(6.0).h(6.0).radius(3.0).fill(theme.color_text_light_solid))
        } else {
            let mut inner = el()
                .w(14.0)
                .h(14.0)
                .radius(7.0)
                .fill(crate::types::alpha_over(bg, theme.color_bg_container))
                .center();
            if cur_checked {
                inner = inner.child(el().w(6.0).h(6.0).radius(3.0).fill(theme.color_text_disabled));
            }
            let mut outer = el().w(16.0).h(16.0).radius(8.0).fill(border_c).center();
            if !self.disabled {
                outer = outer.group_fill(theme.primary.base);
            }
            outer.child(inner)
        };

        let mut root = row()
            .key(self.key.clone())
            .role("radio")
            .label(self.label.clone())
            .checked(cur_checked)
            .w_fit()
            .center_y()
            .gap(8.0)
            .focusable(!self.disabled)
            .keyboard_focus_only()
            .child(dot)
            .child(
                text(self.label)
                    .font(theme.font_base())
                    .color(if self.disabled {
                        theme.color_text_disabled
                    } else {
                        theme.color_text
                    }),
            );
        if !self.disabled {
            root = root.hover_group_pointer().cursor(Cursor::Pointer);
            if !self.has_handler {
                let k = self.key;
                let store = store.clone();
                let scope = scope.to_owned();
                self.acts.press_handler(rune::TxHandler::from_erased(move |_, _| {
                    store.set(&scope, &k, RadioUiState(true));
                }));
            }
        } else {
            root = root.disabled(true).cursor(Cursor::NotAllowed);
        }
        self.acts.apply(root, !self.disabled)
    }
}

/// `Radio.Group` supporting classic radio circles and `Radio.Button` (`Outline` / `Solid`),
/// `block` full-width distribution, `vertical` stacking, `disabled`, sizes, and uncontrolled fallback.
pub struct RadioGroup {
    key: String,
    options: Vec<ChoiceOption>,
    value: String,
    option_type: RadioOptionType,
    button_style: RadioButtonStyle,
    size: Option<ComponentSize>,
    vertical: bool,
    block: bool,
    disabled: bool,
    on_change: Option<StrHandler>,
}

impl RadioGroup {
    pub fn new(key: impl Into<String>, options: Vec<ChoiceOption>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            options,
            value: value.into(),
            option_type: RadioOptionType::Default,
            button_style: RadioButtonStyle::Outline,
            size: None,
            vertical: false,
            block: false,
            disabled: false,
            on_change: None,
        }
    }

    pub fn option_type(mut self, ty: RadioOptionType) -> Self {
        self.option_type = ty;
        self
    }

    pub fn button_style(mut self, style: RadioButtonStyle) -> Self {
        self.button_style = style;
        self
    }

    pub fn size(mut self, size: ComponentSize) -> Self {
        self.size = Some(size);
        self
    }

    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    pub fn block(mut self, block: bool) -> Self {
        self.block = block;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| {
            f(s.downcast::<S>(), v, tx);
        }));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let cur_value = if self.on_change.is_some() {
            self.value
        } else {
            store
                .get::<RadioGroupUiState>(scope, &self.key)
                .map(|s| s.0)
                .unwrap_or(self.value)
        };

        let make_pick_handler = |val: String| -> rune::TxHandler {
            if let Some(h) = self.on_change.clone() {
                rune::TxHandler::from_erased(move |s, tx| h(s, &val, tx))
            } else {
                let g_key = self.key.clone();
                let store = store.clone();
                let scope = scope.to_owned();
                rune::TxHandler::from_erased(move |_, _| {
                    store.set(&scope, &g_key, RadioGroupUiState(val.clone()));
                })
            }
        };

        if self.option_type == RadioOptionType::Default {
            let mut g = if self.vertical {
                col().gap(8.0)
            } else if self.block {
                row().w_full().gap(16.0).justify_between()
            } else {
                row().gap(16.0).flex_wrap()
            }
            .key(self.key.clone())
            .role("radiogroup");
            for opt in self.options {
                let dis = self.disabled || opt.disabled;
                let checked = opt.value == cur_value;
                let mut r = Radio::new(format!("{}/{}", self.key, opt.value), opt.label, checked)
                    .disabled(dis);
                if !dis {
                    r = r.on_press_handler(make_pick_handler(opt.value));
                }
                let built = r.build(cx);
                g = g.child(if self.block && !self.vertical {
                    el().w(0.0).grow(1.0).child(built)
                } else {
                    built
                });
            }
            return g;
        }

        let size = self.size.unwrap_or(theme.component_size);
        let h = theme.size_height(size);
        let font = theme.size_font(size);
        let r = match size {
            ComponentSize::Small => theme.border_radius_sm,
            ComponentSize::Middle => theme.border_radius,
            ComponentSize::Large => theme.border_radius_lg,
        };
        let len = self.options.len();
        let active_idx = self.options.iter().position(|o| o.value == cur_value);
        let pad_x = if size == ComponentSize::Small { 7.0 } else { 15.0 };
        let mut group = if self.vertical {
            if self.block { col().gap(0.0).w_full() } else { col().gap(0.0).w_fit() }
        } else if self.block {
            row().gap(0.0).w_full().center_y()
        } else {
            row().gap(0.0).w_fit().center_y()
        }
        .key(self.key.clone())
        .role("radiogroup");

        for (i, opt) in self.options.into_iter().enumerate() {
            let dis = self.disabled || opt.disabled;
            let active = opt.value == cur_value;
            let corners = if len == 1 {
                [r, r, r, r]
            } else if self.vertical {
                if i == 0 {
                    [r, r, 0.0, 0.0]
                } else if i + 1 == len {
                    [0.0, 0.0, r, r]
                } else {
                    [0.0; 4]
                }
            } else if i == 0 {
                [r, 0.0, 0.0, r]
            } else if i + 1 == len {
                [0.0, r, r, 0.0]
            } else {
                [0.0; 4]
            };

            let (bg, fg, border_c) = if dis {
                let dis_bg = if active {
                    theme.color_fill
                } else {
                    theme.color_bg_container_disabled
                };
                (dis_bg, theme.color_text_disabled, theme.color_border)
            } else if active {
                match self.button_style {
                    RadioButtonStyle::Solid => (
                        theme.primary.base,
                        theme.components.button_primary_color,
                        theme.primary.base,
                    ),
                    RadioButtonStyle::Outline => (theme.color_bg_container, theme.primary.base, theme.primary.base),
                }
            } else {
                (theme.color_bg_container, theme.color_text, theme.color_border)
            };

            let next_active = active_idx == Some(i + 1);
            let sides = if self.vertical {
                let top_b = if i == 0 || active { 1.0 } else { 0.0 };
                let bot_b = if !active && next_active { 0.0 } else { 1.0 };
                [top_b, 1.0, bot_b, 1.0]
            } else {
                let left_b = if i == 0 || active { 1.0 } else { 0.0 };
                let right_b = if !active && next_active { 0.0 } else { 1.0 };
                [1.0, right_b, 1.0, left_b]
            };

            let mut label_el = text(opt.label.clone()).font(font).color(fg);
            if !dis {
                if active && self.button_style == RadioButtonStyle::Outline {
                    label_el = label_el.group_color(theme.primary.hover);
                } else if !active {
                    label_el = label_el.group_color(theme.primary.base);
                }
            }

            let mut item = el()
                .key(format!("{}/{}", self.key, opt.value))
                .role("radio")
                .label(opt.label)
                .checked(active)
                .h(h)
                .px(pad_x)
                .center()
                .corners(corners)
                .fill(bg)
                .border_sides(sides, border_c)
                .border_layout()
                .focusable(!dis)
                .keyboard_focus_only()
                .child(label_el);
            if self.vertical {
                item = item.w_full();
            } else if self.block {
                item = item.w(0.0).grow(1.0);
            }

            if !dis {
                item = item.hover_group_pointer().cursor(Cursor::Pointer);
                if active {
                    match self.button_style {
                        RadioButtonStyle::Solid => {
                            item = item
                                .hover_fill(theme.primary.hover)
                                .hover_border(theme.primary.hover)
                                .press_fill(theme.primary.active)
                                .press_border(theme.primary.active);
                        }
                        RadioButtonStyle::Outline => {
                            item = item
                                .hover_border(theme.primary.hover)
                                .press_border(theme.primary.active);
                        }
                    }
                }
                item = item.on_press(make_pick_handler(opt.value));
            } else {
                item = item.disabled(true).cursor(Cursor::NotAllowed);
            }
            group = group.child(item);
        }
        group
    }
}
