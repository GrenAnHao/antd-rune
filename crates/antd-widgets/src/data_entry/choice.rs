//! Ant Design `Checkbox`, `Radio`, and `Switch` (`Data Entry`).

#[path = "choice_radio.rs"]
mod choice_radio;
#[path = "choice_switch.rs"]
mod choice_switch;

pub use choice_radio::{Radio, RadioButtonStyle, RadioGroup, RadioOptionType, RadioPart};
pub use choice_switch::Switch;

use std::rc::Rc;

use rune::{Cursor, El, Tx, col, el, row, text};
use rune_headless::{Acts, StrHandler};

use crate::context::UiCtx;
use crate::icons::AntIcon;

#[derive(Clone, Copy)]
struct CheckboxUiState(bool);

#[derive(Clone)]
struct CheckboxGroupUiState(Vec<String>);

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

    pub fn build(mut self, cx: &UiCtx) -> El {
        self.disabled = self.disabled || cx.field_disabled();
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let cur_checked = if self.has_handler {
            self.checked
        } else {
            store
                .get::<CheckboxUiState>(scope, &self.key)
                .map(|s| s.0)
                .unwrap_or(self.checked)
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
                    .build(cx),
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
                let store = store.clone();
                let scope = scope.to_owned();
                self.acts.press_handler(rune::TxHandler::from_erased(move |_, _| {
                    store.set(&scope, &k, CheckboxUiState(next_val));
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

impl From<&str> for ChoiceOption {
    fn from(s: &str) -> Self {
        Self::new(s, s)
    }
}

impl From<String> for ChoiceOption {
    fn from(s: String) -> Self {
        Self::new(s.clone(), s)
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

    pub fn build(mut self, cx: &UiCtx) -> El {
        self.disabled = self.disabled || cx.field_disabled();
        let store = cx.store();
        let scope = cx.scope();

        let cur_selected = if self.on_toggle.is_some() {
            self.selected
        } else {
            store
                .get::<CheckboxGroupUiState>(scope, &self.key)
                .map(|s| s.0)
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
                    let store = store.clone();
                    let scope = scope.to_owned();
                    cb = cb.on_press_handler(rune::TxHandler::from_erased(move |_, _| {
                        store.update(
                            &scope,
                            &g_key,
                            || CheckboxGroupUiState(init.clone()),
                            |st| {
                                if let Some(pos) = st.0.iter().position(|x| x == &val) {
                                    st.0.remove(pos);
                                } else {
                                    st.0.push(val.clone());
                                }
                            },
                        );
                    }));
                }
            }
            group = group.child(cb.build(cx));
        }
        group
    }
}
