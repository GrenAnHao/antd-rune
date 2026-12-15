//! Ant Design `Radio` and `RadioGroup` (`Data Entry`) supporting concentric borderless dots,
//! plain string & object `options`, `name`, `option_type`, `button_style`, `block`, `vertical`,
//! arrow-key navigation across enabled items, `RadioPart`, and uncontrolled fallback.

use std::rc::Rc;

use rune::{Cursor, El, Key, KeyEvent, KeyHandler, Tx, col, el, row, text};
use rune_headless::{Acts, StrHandler};

use super::ChoiceOption;
use crate::context::UiCtx;
use crate::primitives::PartModifiers;
use crate::theme::AntTheme;
use crate::types::ComponentSize;

/// Stabilized semantic sub-parts for `Radio` and `RadioGroup`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RadioPart {
    Root,
    Wrapper,
    Indicator,
    Label,
    Button,
}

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

/// Single `Radio` button with concentric borderless indicator, `RadioPart`, and uncontrolled fallback.
pub struct Radio {
    key: String,
    label: String,
    checked: bool,
    disabled: bool,
    has_handler: bool,
    acts: Acts,
    on_key: Option<KeyHandler>,
    parts: PartModifiers<RadioPart>,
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
            on_key: None,
            parts: PartModifiers::new(),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }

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

    pub(crate) fn on_key_handler_inner(mut self, handler: KeyHandler) -> Self {
        self.on_key = Some(handler);
        self
    }

    pub fn parts(mut self, parts: PartModifiers<RadioPart>) -> Self { self.parts.extend_from(parts); self }
    pub fn map_part(mut self, part: RadioPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f); self
    }
    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f); self
    }

    pub(crate) fn build_inner(mut self, cx: &UiCtx, apply_root_mod: bool) -> El {
        self.disabled = self.disabled || cx.field_disabled();
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let cur_checked = if self.has_handler {
            self.checked
        } else {
            store.get::<RadioUiState>(scope, &self.key).map(|s| s.0).unwrap_or(self.checked)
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
            el().w(16.0).h(16.0).radius(8.0).fill(theme.primary.base).group_fill(theme.primary.hover).center()
                .child(el().w(6.0).h(6.0).radius(3.0).fill(theme.color_text_light_solid))
        } else {
            let mut inner = el().w(14.0).h(14.0).radius(7.0)
                .fill(crate::types::alpha_over(bg, theme.color_bg_container)).center();
            if cur_checked {
                inner = inner.child(el().w(6.0).h(6.0).radius(3.0).fill(theme.color_text_disabled));
            }
            let mut outer = el().w(16.0).h(16.0).radius(8.0).fill(border_c).center();
            if !self.disabled {
                outer = outer.group_fill(theme.primary.base);
            }
            outer.child(inner)
        };
        let dot = self.parts.apply_part(RadioPart::Indicator, dot, theme);
        let label_el = self.parts.apply_part(
            RadioPart::Label,
            text(self.label.clone())
                .font(theme.font_base())
                .color(if self.disabled { theme.color_text_disabled } else { theme.color_text }),
            theme,
        );

        let mut root = row()
            .key(self.key.clone()).role("radio").label(self.label).checked(cur_checked)
            .w_fit().center_y().gap(8.0).focusable(!self.disabled).keyboard_focus_only()
            .child(dot).child(label_el);
        if !self.disabled {
            root = root.hover_group_pointer().cursor(Cursor::Pointer);
            if !self.has_handler {
                let (k, store, scope) = (self.key, store.clone(), scope.to_owned());
                self.acts.press_handler(rune::TxHandler::from_erased(move |_, _| {
                    store.set(&scope, &k, RadioUiState(true));
                }));
            }
        } else {
            root = root.disabled(true).cursor(Cursor::NotAllowed);
        }
        let mut inner_el = self.acts.apply(root, !self.disabled);
        if let Some(kh) = self.on_key {
            inner_el = inner_el.on_key_handler(kh);
        }
        let item = self.parts.apply_part(RadioPart::Wrapper, inner_el, theme);
        if apply_root_mod { self.parts.apply_root(item, theme) } else { item }
    }

    pub fn build(self, cx: &UiCtx) -> El {
        self.build_inner(cx, true)
    }
}

/// `Radio.Group` supporting string/structured `options`, `name`, classic radio circles and
/// `Radio.Button` (`Outline` / `Solid`), `block` full-width distribution, `vertical` stacking,
/// arrow-key navigation, `disabled`, sizes, `RadioPart`, and uncontrolled fallback.
pub struct RadioGroup {
    key: String,
    options: Vec<ChoiceOption>,
    value: String,
    name: Option<String>,
    option_type: RadioOptionType,
    button_style: RadioButtonStyle,
    size: Option<ComponentSize>,
    vertical: bool,
    block: bool,
    disabled: bool,
    on_change: Option<StrHandler>,
    parts: PartModifiers<RadioPart>,
}

impl RadioGroup {
    pub fn new(
        key: impl Into<String>,
        options: impl IntoIterator<Item = impl Into<ChoiceOption>>,
        value: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            options: options.into_iter().map(Into::into).collect(),
            value: value.into(),
            name: None,
            option_type: RadioOptionType::Default,
            button_style: RadioButtonStyle::Outline,
            size: None,
            vertical: false,
            block: false,
            disabled: false,
            on_change: None,
            parts: PartModifiers::new(),
        }
    }

    /// Creates a `RadioGroup` directly from plain string options (`options={['Apple', 'Pear']}`).
    pub fn new_strings<I, S>(key: impl Into<String>, options: I, value: impl Into<String>) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let opts: Vec<ChoiceOption> = options.into_iter().map(|s| {
            let st = s.into();
            ChoiceOption::new(st.clone(), st)
        }).collect();
        Self::new(key, opts, value)
    }

    pub fn name(mut self, name: impl Into<String>) -> Self { self.name = Some(name.into()); self }
    pub fn option_type(mut self, ty: RadioOptionType) -> Self { self.option_type = ty; self }
    pub fn button_style(mut self, style: RadioButtonStyle) -> Self { self.button_style = style; self }
    pub fn size(mut self, size: ComponentSize) -> Self { self.size = Some(size); self }
    pub fn vertical(mut self, vertical: bool) -> Self { self.vertical = vertical; self }
    pub fn block(mut self, block: bool) -> Self { self.block = block; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + 'static) -> Self {
        self.on_change = Some(Rc::new(move |s: rune::StateAccess<'_>, v, tx| f(s.downcast::<S>(), v, tx)));
        self
    }

    pub fn parts(mut self, parts: PartModifiers<RadioPart>) -> Self { self.parts.extend_from(parts); self }
    pub fn map_part(mut self, part: RadioPart, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_part(part, f); self
    }
    pub fn map_root(mut self, f: impl Fn(El, &AntTheme) -> El + 'static) -> Self {
        self.parts.push_root(f); self
    }

    pub fn build(mut self, cx: &UiCtx) -> El {
        self.disabled = self.disabled || cx.field_disabled();
        self.size = self.size.or(cx.field_size());
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();

        let cur_value = if self.on_change.is_some() {
            self.value
        } else {
            store.get::<RadioGroupUiState>(scope, &self.key).map(|s| s.0).unwrap_or(self.value)
        };

        let pick_fn: Rc<dyn Fn(rune::StateAccess<'_>, &str, &mut Tx)> = if let Some(h) = self.on_change.clone() {
            h
        } else {
            let (g_key, store, scope) = (self.key.clone(), store.clone(), scope.to_owned());
            Rc::new(move |_, val: &str, _| {
                store.set(&scope, &g_key, RadioGroupUiState(val.to_owned()));
            })
        };

        let make_pick_handler = |val: String| -> rune::TxHandler {
            let pf = pick_fn.clone();
            rune::TxHandler::from_erased(move |s, tx| pf(s, &val, tx))
        };

        let enabled_vals: Vec<String> = self.options.iter()
            .filter(|o| !(self.disabled || o.disabled))
            .map(|o| o.value.clone())
            .collect();
        let make_arrow_handler = |cur_opt_val: String| -> KeyHandler {
            let pf = pick_fn.clone();
            let g_key = self.key.clone();
            let vals = enabled_vals.clone();
            KeyHandler::from_erased(move |s, ev: &KeyEvent, tx| {
                let delta: isize = match ev.key {
                    Key::Right | Key::Down => 1,
                    Key::Left | Key::Up => -1,
                    _ => return false,
                };
                if vals.len() < 2 {
                    return false;
                }
                let pos = vals.iter().position(|v| v == &cur_opt_val).unwrap_or(0) as isize;
                let n = vals.len() as isize;
                let next_idx = (pos + delta).rem_euclid(n) as usize;
                let next_val = &vals[next_idx];
                pf(s, next_val, tx);
                tx.focus(&format!("{g_key}/{next_val}"), true);
                true
            })
        };
        let group_aria = self.name.unwrap_or_else(|| "Radio group".into());

        if self.option_type == RadioOptionType::Default {
            let mut g = if self.vertical {
                col().gap(8.0)
            } else if self.block {
                row().w_full().gap(16.0).justify_between()
            } else {
                row().gap(16.0).flex_wrap()
            }
            .key(self.key.clone()).role("radiogroup").label(group_aria);

            for opt in self.options {
                let dis = self.disabled || opt.disabled;
                let checked = opt.value == cur_value;
                let mut r = Radio::new(format!("{}/{}", self.key, opt.value), opt.label, checked)
                    .disabled(dis)
                    .parts(self.parts.clone());
                if !dis {
                    r = r
                        .on_press_handler(make_pick_handler(opt.value.clone()))
                        .on_key_handler_inner(make_arrow_handler(opt.value));
                }
                let built = r.build_inner(cx, false);
                g = g.child(if self.block && !self.vertical { el().w(0.0).grow(1.0).child(built) } else { built });
            }
            return self.parts.apply_root(g, theme);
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
        .key(self.key.clone()).role("radiogroup").label(group_aria);

        for (i, opt) in self.options.into_iter().enumerate() {
            let dis = self.disabled || opt.disabled;
            let active = opt.value == cur_value;
            let corners = if len == 1 {
                [r, r, r, r]
            } else if self.vertical {
                if i == 0 { [r, r, 0.0, 0.0] } else if i + 1 == len { [0.0, 0.0, r, r] } else { [0.0; 4] }
            } else if i == 0 {
                [r, 0.0, 0.0, r]
            } else if i + 1 == len {
                [0.0, r, r, 0.0]
            } else {
                [0.0; 4]
            };

            let (bg, fg, border_c) = if dis {
                (if active { theme.color_fill } else { theme.color_bg_container_disabled }, theme.color_text_disabled, theme.color_border)
            } else if active {
                match self.button_style {
                    RadioButtonStyle::Solid => (theme.primary.base, theme.components.button_primary_color, theme.primary.base),
                    RadioButtonStyle::Outline => (theme.color_bg_container, theme.primary.base, theme.primary.base),
                }
            } else {
                (theme.color_bg_container, theme.color_text, theme.color_border)
            };

            let next_active = active_idx == Some(i + 1);
            let sides = if self.vertical {
                [if i == 0 || active { 1.0 } else { 0.0 }, 1.0, if !active && next_active { 0.0 } else { 1.0 }, 1.0]
            } else {
                [1.0, if !active && next_active { 0.0 } else { 1.0 }, 1.0, if i == 0 || active { 1.0 } else { 0.0 }]
            };

            let mut label_el = text(opt.label.clone()).font(font).color(fg);
            if !dis {
                if active && self.button_style == RadioButtonStyle::Outline {
                    label_el = label_el.group_color(theme.primary.hover);
                } else if !active {
                    label_el = label_el.group_color(theme.primary.base);
                }
            }
            let label_el = self.parts.apply_part(RadioPart::Label, label_el, theme);

            let mut item = el()
                .key(format!("{}/{}", self.key, opt.value)).role("radio").label(opt.label).checked(active)
                .h(h).px(pad_x).center().corners(corners).fill(bg)
                .border_sides(sides, border_c).border_layout()
                .focusable(!dis).keyboard_focus_only().child(label_el);
            if self.vertical { item = item.w_full(); } else if self.block { item = item.w(0.0).grow(1.0); }

            if !dis {
                item = item.hover_group_pointer().cursor(Cursor::Pointer);
                if active {
                    match self.button_style {
                        RadioButtonStyle::Solid => {
                            item = item.hover_fill(theme.primary.hover).hover_border(theme.primary.hover)
                                .press_fill(theme.primary.active).press_border(theme.primary.active);
                        }
                        RadioButtonStyle::Outline => {
                            item = item.hover_border(theme.primary.hover).press_border(theme.primary.active);
                        }
                    }
                }
                item = item.on_press(make_pick_handler(opt.value.clone())).on_key_handler(make_arrow_handler(opt.value));
            } else {
                item = item.disabled(true).cursor(Cursor::NotAllowed);
            }
            group = group.child(self.parts.apply_part(RadioPart::Button, item, theme));
        }
        self.parts.apply_root(group, theme)
    }
}
