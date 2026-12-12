//! Ant Design `Checkbox`, `Radio`, and `Switch` (`Data Entry`).

use std::rc::Rc;

use rune::{Cursor, El, Tx, col, el, row, text};
use rune_headless::{Acts, StrHandler};

use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, rgba};

// ─────────────────────────────────────────────────────────────────────────────
// Checkbox & CheckboxGroup
// ─────────────────────────────────────────────────────────────────────────────

/// Ant Design `Checkbox` supporting `checked`, `indeterminate`, `disabled`, and label.
pub struct Checkbox {
    key: String,
    label: Option<String>,
    aria_label: Option<String>,
    checked: bool,
    indeterminate: bool,
    disabled: bool,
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
        self.acts.press(f);
        self
    }

    pub fn on_change_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.press_tx(f);
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let active = self.checked && !self.indeterminate;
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
            .key(self.key)
            .role("checkbox")
            .checked(self.checked)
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
    on_toggle: Option<StrHandler>,
}

impl CheckboxGroup {
    pub fn new(key: impl Into<String>, options: Vec<ChoiceOption>, selected: Vec<String>) -> Self {
        Self {
            key: key.into(),
            options,
            selected,
            vertical: false,
            on_toggle: None,
        }
    }

    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    pub fn on_toggle<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| {
            f(s.downcast::<S>(), v, tx);
        }));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let mut group = if self.vertical {
            col().gap(8.0)
        } else {
            row().gap(16.0).flex_wrap()
        }
        .key(self.key.clone())
        .role("group");

        for opt in self.options {
            let checked = self.selected.iter().any(|v| v == &opt.value);
            let mut cb = Checkbox::new(format!("{}/{}", self.key, opt.value), checked)
                .label(opt.label)
                .disabled(opt.disabled);
            if !opt.disabled {
                if let Some(h) = self.on_toggle.clone() {
                    let val = opt.value.clone();
                    cb.acts.press_handler(rune::TxHandler::from_erased(move |s, tx| h(s, &val, tx)));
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

/// Single `Radio` button.
pub struct Radio {
    key: String,
    label: String,
    checked: bool,
    disabled: bool,
    acts: Acts,
}

impl Radio {
    pub fn new(key: impl Into<String>, label: impl Into<String>, checked: bool) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            checked,
            disabled: false,
            acts: Acts::new(),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let border_c = if self.disabled {
            theme.color_border
        } else if self.checked {
            theme.primary.base
        } else {
            theme.color_border
        };
        let bg = if self.disabled {
            theme.color_bg_container_disabled
        } else if self.checked {
            theme.primary.base
        } else {
            theme.color_bg_container
        };

        let mut dot = el()
            .w(16.0)
            .h(16.0)
            .radius(8.0)
            .fill(bg)
            .border(1.0, border_c)
            .border_layout()
            .center();
        if !self.disabled {
            if self.checked {
                dot = dot
                    .group_fill(theme.primary.hover)
                    .group_border(theme.primary.hover);
            } else {
                dot = dot.group_border(theme.primary.base);
            }
        }
        if self.checked {
            dot = dot.child(
                el().w(6.0).h(6.0).radius(3.0).fill(if self.disabled {
                    theme.color_text_disabled
                } else {
                    theme.color_text_light_solid
                }),
            );
        }

        let mut root = row()
            .key(self.key)
            .role("radio")
            .label(self.label.clone())
            .checked(self.checked)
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
        } else {
            root = root.disabled(true).cursor(Cursor::NotAllowed);
        }
        self.acts.apply(root, !self.disabled)
    }
}

/// `Radio.Group` supporting classic radio circles and `Radio.Button` (`Outline` / `Solid`).
pub struct RadioGroup {
    key: String,
    options: Vec<ChoiceOption>,
    value: String,
    option_type: RadioOptionType,
    button_style: RadioButtonStyle,
    size: Option<ComponentSize>,
    vertical: bool,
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

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| {
            f(s.downcast::<S>(), v, tx);
        }));
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        if self.option_type == RadioOptionType::Default {
            let mut g = if self.vertical {
                col().gap(8.0)
            } else {
                row().gap(16.0).flex_wrap()
            }
            .key(self.key.clone())
            .role("radiogroup");
            for opt in self.options {
                let checked = opt.value == self.value;
                let mut r = Radio::new(format!("{}/{}", self.key, opt.value), opt.label, checked)
                    .disabled(opt.disabled);
                if !opt.disabled {
                    if let Some(h) = self.on_change.clone() {
                        let val = opt.value.clone();
                        r.acts.press_handler(rune::TxHandler::from_erased(move |s, tx| h(s, &val, tx)));
                    }
                }
                g = g.child(r.build(theme));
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
        let active_idx = self.options.iter().position(|o| o.value == self.value);
        let pad_x = if size == ComponentSize::Small { 7.0 } else { 15.0 };
        let mut group = if self.vertical {
            col().gap(0.0).w_fit()
        } else {
            row().gap(0.0).w_fit().center_y()
        }
        .key(self.key.clone())
        .role("radiogroup");

        for (i, opt) in self.options.into_iter().enumerate() {
            let active = opt.value == self.value;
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

            let (bg, fg, border_c) = if opt.disabled {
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
            if !opt.disabled {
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
                .focusable(!opt.disabled)
                .keyboard_focus_only()
                .child(label_el);
            if self.vertical {
                item = item.w_full();
            }

            if !opt.disabled {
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
                if let Some(h_cb) = self.on_change.clone() {
                    let val = opt.value.clone();
                    item = item.on_press(rune::TxHandler::from_erased(move |s, tx| h_cb(s, &val, tx)));
                }
            } else {
                item = item.disabled(true).cursor(Cursor::NotAllowed);
            }
            group = group.child(item);
        }
        group
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Switch
// ─────────────────────────────────────────────────────────────────────────────

/// Ant Design `Switch` toggle with smooth spring handle, labels, loading, and sizes.
pub struct Switch {
    key: String,
    checked: bool,
    disabled: bool,
    loading: bool,
    small: bool,
    checked_text: Option<String>,
    unchecked_text: Option<String>,
    label: Option<String>,
    acts: Acts,
}

impl Switch {
    pub fn new(key: impl Into<String>, checked: bool) -> Self {
        Self {
            key: key.into(),
            checked,
            disabled: false,
            loading: false,
            small: false,
            checked_text: None,
            unchecked_text: None,
            label: None,
            acts: Acts::new(),
        }
    }

    pub fn small(mut self, small: bool) -> Self {
        self.small = small;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn checked_children(mut self, label: impl Into<String>) -> Self {
        self.checked_text = Some(label.into());
        self
    }

    pub fn unchecked_children(mut self, label: impl Into<String>) -> Self {
        self.unchecked_text = Some(label.into());
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.press(f);
        self
    }

    pub fn on_change_tx<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.acts.press_tx(f);
        self
    }

    pub fn build(self, theme: &AntTheme) -> El {
        let (base_w, h, knob_sz, inner_min, inner_max): (f32, f32, f32, f32, f32) = if self.small {
            (28.0, 16.0, 12.0, 6.0, 18.0)
        } else {
            (44.0, 22.0, 18.0, 9.0, 24.0)
        };
        let label_px = |s: &str| -> f32 {
            let scale = if self.small { 0.85 } else { 1.0 };
            s.chars()
                .map(|c| if c.is_ascii() { 7.2 } else { 12.5 })
                .sum::<f32>()
                * scale
        };
        let max_lbl_w = self
            .checked_text
            .as_deref()
            .map_or(0.0_f32, label_px)
            .max(self.unchecked_text.as_deref().map_or(0.0_f32, label_px));
        let label_extra = if max_lbl_w > 0.0 {
            (max_lbl_w + inner_min + inner_max).ceil()
        } else {
            0.0
        };
        let w = base_w.max(label_extra);
        let pad = 2.0;
        let knob_x = if self.checked { w - knob_sz - pad } else { pad };

        let track_bg = if self.checked {
            theme.primary.base
        } else {
            theme.color_text_quaternary
        };
        let hover_bg = if self.checked {
            theme.primary.hover
        } else {
            theme.color_text_tertiary
        };

        let mut knob = el()
            .key(format!("{}/knob", self.key))
            .w(knob_sz)
            .h(knob_sz)
            .radius(knob_sz * 0.5)
            .fill(theme.color_text_light_solid)
            .center()
            .box_shadow(rune::Shadow {
                y: 2.0,
                blur: 4.0,
                color: rgba(0, 35, 11, 0.20),
                ..rune::Shadow::default()
            })
            .absolute(knob_x, pad)
            .motion(rune::tok::motion::SNAPPY);

        if self.loading {
            let ic_sz = if self.small { 9.0 } else { 12.0 };
            let ring_c = if self.checked {
                theme.primary.base
            } else {
                rgba(0, 0, 0, 0.65)
            };
            knob = knob.child(
                AntIcon::new(&crate::icons::LOADING)
                    .size(ic_sz)
                    .color(ring_c)
                    .spin(true)
                    .build(theme),
            );
        }

        let interactive = !self.disabled && !self.loading;
        let a11y_lbl = self
            .label
            .or_else(|| self.checked_text.clone())
            .or_else(|| self.unchecked_text.clone())
            .unwrap_or_else(|| "Switch".into());

        let mut track = el()
            .key(self.key.clone())
            .role("switch")
            .label(a11y_lbl)
            .checked(self.checked)
            .w(w)
            .h(h)
            .radius(h * 0.5)
            .fill(track_bg)
            .motion(rune::tok::motion::SNAPPY)
            .focusable(interactive)
            .keyboard_focus_only();

        let inner_font = if self.small {
            rune::TextStyle::new(10.0, 400.0).lh(14.0)
        } else {
            rune::TextStyle::new(theme.font_size_sm, 400.0).lh(16.0)
        };
        if self.checked {
            if let Some(ct) = self.checked_text {
                track = track.child(
                    row()
                        .w(w)
                        .h(h)
                        .pl(inner_min)
                        .pr(inner_max)
                        .center()
                        .child(text(ct).font(inner_font).color(theme.color_text_light_solid)),
                );
            }
        } else if let Some(ut) = self.unchecked_text {
            track = track.child(
                row()
                    .w(w)
                    .h(h)
                    .pl(inner_max)
                    .pr(inner_min)
                    .center()
                    .child(text(ut).font(inner_font).color(theme.color_text_light_solid)),
            );
        }

        track = track.child(knob);
        if interactive {
            track = track.hover_fill(hover_bg).cursor(Cursor::Pointer);
        } else {
            track = track.opacity(0.65).cursor(Cursor::NotAllowed);
            if self.disabled {
                track = track.disabled(true);
            }
        }
        self.acts.apply(track, interactive)
    }
}
