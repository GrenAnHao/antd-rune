//! Ant Design `Checkbox`, `Radio`, and `Switch` (`Data Entry`).

#[path = "choice_switch.rs"]
mod choice_switch;

pub use choice_switch::{Switch, clear_switch_cache};

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use rune::{Cursor, El, Tx, col, el, row, text};
use rune_headless::{Acts, StrHandler};

use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::ComponentSize;

thread_local! {
    static CHECKBOX_UI: RefCell<HashMap<String, bool>> = RefCell::new(HashMap::new());
    static CHECKBOX_GROUP_UI: RefCell<HashMap<String, Vec<String>>> = RefCell::new(HashMap::new());
    static RADIO_UI: RefCell<HashMap<String, bool>> = RefCell::new(HashMap::new());
    static RADIO_GROUP_UI: RefCell<HashMap<String, String>> = RefCell::new(HashMap::new());
}

/// Clears uncontrolled `Checkbox`/`Radio`/`Switch` caches (useful for isolated tests).
pub fn clear_choice_cache() {
    CHECKBOX_UI.with(|m| m.borrow_mut().clear());
    CHECKBOX_GROUP_UI.with(|m| m.borrow_mut().clear());
    RADIO_UI.with(|m| m.borrow_mut().clear());
    RADIO_GROUP_UI.with(|m| m.borrow_mut().clear());
    clear_switch_cache();
}

// ─────────────────────────────────────────────────────────────────────────────
// Checkbox & CheckboxGroup
// ─────────────────────────────────────────────────────────────────────────────

/// Ant Design `Checkbox` supporting `checked`, `indeterminate`, `disabled`, label, and uncontrolled fallback.
pub struct Checkbox {
    key: String,
    label: Option<String>,
    aria_label: Option<String>,
    checked: bool,
    indeterminate: bool,
    disabled: bool,
    has_handler: bool,
    acts: Acts,
}

impl Checkbox {
    pub fn new(key: impl Into<String>, checked: bool) -> Self {
        Self {
            key: key.into(),
            label: None,
            aria_label: None,
            checked,
            indeterminate: false,
            disabled: false,
            has_handler: false,
            acts: Acts::new(),
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub(crate) fn on_press_handler(mut self, handler: rune::TxHandler) -> Self {
        self.has_handler = true;
        self.acts.press_handler(handler);
        self
    }

    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.has_handler = true;
        self.acts.press(f);
        self
    }

    pub fn on_change_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.has_handler = true;
        self.acts.press_tx(f);
        self
    }

    pub fn build(mut self, theme: &AntTheme) -> El {
        let cur_checked = if self.has_handler {
            self.checked
        } else {
            CHECKBOX_UI.with(|m| m.borrow().get(&self.key).copied()).unwrap_or(self.checked)
        };
        let active = cur_checked && !self.indeterminate;
        let (box_bg, box_border) = if self.disabled {
            (theme.color_bg_container_disabled, theme.color_border)
        } else if active {
            (theme.primary.base, theme.primary.base)
        } else {
            (theme.color_bg_container, theme.color_border)
        };

        let mut indicator = el()
            .w(16.0)
            .h(16.0)
            .radius(theme.border_radius_sm)
            .fill(box_bg)
            .border(1.0, box_border)
            .border_layout()
            .center();
        if !self.disabled {
            if active {
                indicator = indicator
                    .group_fill(theme.primary.hover)
                    .group_border(theme.primary.hover);
            } else {
                indicator = indicator.group_border(theme.primary.base);
            }
        }
        if active {
            let tick_c = if self.disabled {
                theme.color_text_disabled
            } else {
                theme.color_text_light_solid
            };
            indicator = indicator.child(
                AntIcon::new(&crate::icons::CHECK)
                    .size(11.0)
                    .color(tick_c)
                    .build(theme),
            );
        } else if self.indeterminate {
            indicator = indicator.child(
                el().w(8.0)
                    .h(8.0)
                    .radius(1.5)
                    .fill(if self.disabled {
                        theme.color_text_disabled
                    } else {
                        theme.primary.base
                    }),
            );
        }

        let mut root = row()
            .key(self.key.clone())
            .role("checkbox")
            .checked(cur_checked)
            .w_fit()
            .center_y()
            .gap(8.0)
            .focusable(!self.disabled)
            .keyboard_focus_only();
        if let Some(lbl) = self.label {
            let a11y = self.aria_label.unwrap_or_else(|| lbl.clone());
            root = root.label(a11y).child(indicator).child(
                text(lbl)
                    .font(theme.font_base())
                    .color(if self.disabled {
                        theme.color_text_disabled
                    } else {
                        theme.color_text
                    }),
            );
        } else {
            let a11y = self.aria_label.unwrap_or_else(|| "Checkbox".into());
            root = root.label(a11y).child(indicator);
        }

        if !self.disabled {
            root = root.hover_group_pointer().cursor(Cursor::Pointer);
            if !self.has_handler {
                let k = self.key;
                let next_val = !cur_checked;
                self.acts.press_handler(rune::TxHandler::from_erased(move |_, _| {
                    CHECKBOX_UI.with(|m| {
                        m.borrow_mut().insert(k.clone(), next_val);
                    });
                }));
            }
        } else {
            root = root.disabled(true).cursor(Cursor::NotAllowed);
        }
        self.acts.apply(root, !self.disabled)
    }
}

/// Option entry for `CheckboxGroup` and `RadioGroup`.
#[derive(Clone)]
pub struct ChoiceOption {
    pub value: String,
    pub label: String,
    pub disabled: bool,
}

impl ChoiceOption {
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Multi-checkbox group (`Checkbox.Group`).
pub struct CheckboxGroup {
    key: String,
    options: Vec<ChoiceOption>,
    selected: Vec<String>,
    vertical: bool,
    disabled: bool,
    on_toggle: Option<StrHandler>,
}

impl CheckboxGroup {
    pub fn new(key: impl Into<String>, options: Vec<ChoiceOption>, selected: Vec<String>) -> Self {
        Self {
            key: key.into(),
            options,
            selected,
            vertical: false,
            disabled: false,
            on_toggle: None,
        }
    }

    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| {
            f(s.downcast::<S>(), v, tx);
        }));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let cur_selected = if self.on_toggle.is_some() {
            self.selected
        } else {
            CHECKBOX_GROUP_UI
                .with(|m| m.borrow().get(&self.key).cloned())
                .unwrap_or(self.selected)
        };
        let mut group = if self.vertical {
            col().gap(8.0)
        } else {
            row().gap(16.0).flex_wrap()
        }
        .key(self.key.clone())
        .role("group");

        for opt in self.options {
            let dis = self.disabled || opt.disabled;
            let checked = cur_selected.iter().any(|v| v == &opt.value);
            let mut cb = Checkbox::new(format!("{}/{}", self.key, opt.value), checked)
                .label(opt.label)
                .disabled(dis);
            if !dis {
                if let Some(h) = self.on_toggle.clone() {
                    let val = opt.value.clone();
                    cb = cb.on_press_handler(rune::TxHandler::from_erased(move |s, tx| h(s, &val, tx)));
                } else {
                    let g_key = self.key.clone();
                    let val = opt.value.clone();
                    let init = cur_selected.clone();
                    cb = cb.on_press_handler(rune::TxHandler::from_erased(move |_, _| {
                        CHECKBOX_GROUP_UI.with(|m| {
                            let mut map = m.borrow_mut();
                            let list = map.entry(g_key.clone()).or_insert_with(|| init.clone());
                            if let Some(pos) = list.iter().position(|x| x == &val) {
                                list.remove(pos);
                            } else {
                                list.push(val.clone());
                            }
                        });
                    }));
                }
            }
            group = group.child(cb.build(theme));
        }
        group
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Radio & RadioGroup
// ─────────────────────────────────────────────────────────────────────────────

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

    pub fn build(mut self, theme: &AntTheme) -> El {
        let cur_checked = if self.has_handler {
            self.checked
        } else {
            RADIO_UI.with(|m| m.borrow().get(&self.key).copied()).unwrap_or(self.checked)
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
                self.acts.press_handler(rune::TxHandler::from_erased(move |_, _| {
                    RADIO_UI.with(|m| {
                        m.borrow_mut().insert(k.clone(), true);
                    });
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

    pub fn build(self, theme: &AntTheme) -> El {
        let cur_value = if self.on_change.is_some() {
            self.value
        } else {
            RADIO_GROUP_UI
                .with(|m| m.borrow().get(&self.key).cloned())
                .unwrap_or(self.value)
        };

        let make_pick_handler = |val: String| -> rune::TxHandler {
            if let Some(h) = self.on_change.clone() {
                rune::TxHandler::from_erased(move |s, tx| h(s, &val, tx))
            } else {
                let g_key = self.key.clone();
                rune::TxHandler::from_erased(move |_, _| {
                    RADIO_GROUP_UI.with(|m| {
                        m.borrow_mut().insert(g_key.clone(), val.clone());
                    });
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
                let built = r.build(theme);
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
