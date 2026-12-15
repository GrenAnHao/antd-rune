//! Ant Design `Tag` and `CheckableTag` (`Data Display`) with v6 variants, icons, disabled state,
//! and uncontrolled toggle/close fallback.

use rune::{Color, Cursor, El, Tx, el, row, text};
use rune_headless::Acts;

use crate::context::UiCtx;
use crate::icons::AntIcon;
use crate::primitives::IconSource;
use crate::types::{PresetColor, relative_luminance};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct TagClosedState(bool);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct CheckableTagState(bool);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TagColor {
    #[default]
    Default,
    Success,
    Processing,
    Warning,
    Error,
    Preset(PresetColor),
    Custom(Color),
}

/// Ant Design v6 `Tag` surface variant (`Filled`, `Outlined`, `Solid`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TagVariant {
    #[default]
    Outlined,
    Filled,
    Solid,
}

/// Ant Design categorical `Tag` supporting 13 presets, semantic statuses, icons, disabled state, and close `×`.
pub struct Tag {
    key: Option<String>,
    label: String,
    color: TagColor,
    bordered: bool,
    solid: bool,
    variant: Option<TagVariant>,
    disabled: bool,
    block: bool,
    icon: Option<IconSource>,
    icon_spin: bool,
    closable: bool,
    close_icon: Option<IconSource>,
    on_close: Option<rune::TxHandler>,
}

impl Tag {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            key: None,
            label: label.into(),
            color: TagColor::Default,
            bordered: true,
            solid: false,
            variant: None,
            disabled: false,
            block: false,
            icon: None,
            icon_spin: false,
            closable: false,
            close_icon: None,
            on_close: None,
        }
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    pub fn color(mut self, color: TagColor) -> Self {
        self.color = color;
        self
    }

    pub fn preset(mut self, preset: PresetColor) -> Self {
        self.color = TagColor::Preset(preset);
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn solid(mut self, solid: bool) -> Self {
        self.solid = solid;
        self
    }

    /// Ant Design v6 `variant` (`Outlined` | `Filled` | `Solid`).
    pub fn variant(mut self, variant: TagVariant) -> Self {
        self.variant = Some(variant);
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

    pub fn icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Spins the leading icon (matching Ant Design `processing` Tag with `<SyncOutlined spin />`).
    pub fn icon_spin(mut self, spin: bool) -> Self {
        self.icon_spin = spin;
        self
    }

    /// Shows the `×` close button with uncontrolled self-hide fallback if `on_close` is omitted.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// Customizes the tag close button icon (defaults to `CloseOutlined`).
    pub fn close_icon(mut self, icon: impl Into<IconSource>) -> Self {
        self.closable = true;
        self.close_icon = Some(icon.into());
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        self.closable = true;
        self.on_close = Some(rune::TxHandler::new(f));
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();
        if self.on_close.is_none() && self.closable {
            if let Some(ref k) = self.key {
                if store
                    .get::<TagClosedState>(scope, k)
                    .is_some_and(|st| st.0)
                {
                    return el().w(0.0).h(0.0);
                }
            }
        }

        let effective_variant = self.variant.unwrap_or(if self.solid {
            TagVariant::Solid
        } else if self.bordered {
            TagVariant::Outlined
        } else {
            TagVariant::Filled
        });
        let is_solid = effective_variant == TagVariant::Solid;
        let show_border = effective_variant == TagVariant::Outlined;

        let ramp_fg = |ramp: &crate::theme::ColorRamp| {
            if theme.dark { ramp.text } else { ramp.steps[6] }
        };
        let (bg, border_c, fg) = if self.disabled {
            (
                theme.color_bg_container_disabled,
                theme.color_border,
                theme.color_text_disabled,
            )
        } else {
            match self.color {
                TagColor::Default => match effective_variant {
                    TagVariant::Solid => (theme.color_text, theme.color_text, theme.color_bg_container),
                    TagVariant::Outlined => (theme.color_fill_quaternary, theme.color_border, theme.color_text),
                    TagVariant::Filled => (theme.color_fill_tertiary, Color::TRANSPARENT, theme.color_text),
                },
                TagColor::Success => {
                    if is_solid {
                        (theme.success.base, theme.success.base, theme.color_text_light_solid)
                    } else {
                        (theme.success.bg, theme.success.border, ramp_fg(&theme.success))
                    }
                }
                TagColor::Processing => {
                    if is_solid {
                        (theme.info.base, theme.info.base, theme.color_text_light_solid)
                    } else {
                        (theme.info.bg, theme.info.border, ramp_fg(&theme.info))
                    }
                }
                TagColor::Warning => {
                    if is_solid {
                        (theme.warning.base, theme.warning.base, theme.color_text_light_solid)
                    } else {
                        (theme.warning.bg, theme.warning.border, ramp_fg(&theme.warning))
                    }
                }
                TagColor::Error => {
                    if is_solid {
                        (theme.error.base, theme.error.base, theme.color_text_light_solid)
                    } else {
                        (theme.error.bg, theme.error.border, ramp_fg(&theme.error))
                    }
                }
                TagColor::Preset(p) => {
                    let ramp = theme.preset(p);
                    if is_solid {
                        (ramp.base, ramp.base, theme.color_text_light_solid)
                    } else {
                        (ramp.bg, ramp.border, ramp_fg(&ramp))
                    }
                }
                TagColor::Custom(c) => {
                    let custom_fg = if relative_luminance(c) > 0.62 {
                        theme.color_text
                    } else {
                        theme.color_text_light_solid
                    };
                    (c, c, custom_fg)
                }
            }
        };

        let mut tag = row()
            .px(7.0)
            .h(22.0)
            .gap(4.0)
            .center_y()
            .radius(theme.border_radius_sm)
            .fill(bg);
        if self.block {
            tag = tag.w_full();
        } else {
            tag = tag.w_fit();
        }
        if let Some(key) = &self.key {
            tag = tag.key(key.clone());
        }
        if self.disabled {
            tag = tag.cursor(Cursor::NotAllowed);
        }
        if show_border && !is_solid && !matches!(self.color, TagColor::Custom(_)) {
            tag = tag.border(1.0, border_c).border_layout();
        }
        if let Some(ic) = self.icon {
            tag = tag.child(
                AntIcon::new(ic)
                    .size(12.0)
                    .color(fg)
                    .spin(self.icon_spin)
                    .build(cx),
            );
        }
        tag = tag.child(text(self.label).font(theme.font_sm()).color(fg));

        if self.closable {
            let is_solid_style = !self.disabled && (is_solid || matches!(self.color, TagColor::Custom(_)));
            let close_fg = if self.disabled {
                theme.color_text_disabled
            } else if matches!(self.color, TagColor::Default) && !is_solid_style {
                theme.color_text_tertiary
            } else {
                fg.alpha(0.75)
            };
            let close_hover_fg = if matches!(self.color, TagColor::Default) && !is_solid_style {
                theme.color_text
            } else {
                fg
            };
            let close_hover_bg = if is_solid_style {
                Color::WHITE.alpha(0.18)
            } else {
                theme.color_fill_secondary
            };
            let close_handler = if self.disabled {
                None
            } else if let Some(h) = self.on_close {
                Some(h)
            } else {
                self.key.clone().map(|k| {
                    let st = store.clone();
                    let sc = scope.to_owned();
                    rune::TxHandler::from_erased(move |_, _| {
                        st.set(&sc, &k, TagClosedState(true));
                    })
                })
            };
            let mut x = el()
                .key(format!("{}-close", self.key.as_deref().unwrap_or("tag")))
                .role("button")
                .label(cx.locale().common.close.clone())
                .w(14.0)
                .h(14.0)
                .radius(theme.border_radius_xs)
                .center()
                .focusable(!self.disabled)
                .keyboard_focus_only();
            let close_src = self
                .close_icon
                .unwrap_or_else(|| (&crate::icons::CLOSE).into());
            let mut close_ic = AntIcon::new(close_src).size(10.0).color(close_fg);
            if self.disabled {
                x = x.disabled(true).cursor(Cursor::NotAllowed);
            } else {
                x = x
                    .hover_group_pointer()
                    .hover_fill(close_hover_bg)
                    .cursor(Cursor::Pointer);
                close_ic = close_ic.group_color(close_hover_fg);
                if let Some(ch) = close_handler {
                    x = x.on_press(ch);
                }
            }
            tag = tag.child(x.child(close_ic.build(cx)));
        }
        tag
    }
}

/// Interactive toggleable pill (`Tag.CheckableTag`) with uncontrolled fallback when `on_change` is omitted.
pub struct CheckableTag {
    key: String,
    label: String,
    checked: bool,
    disabled: bool,
    has_handler: bool,
    acts: Acts,
}

impl CheckableTag {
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

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.has_handler = true;
        self.acts.press(f);
        self
    }

    pub fn build(self, cx: &UiCtx) -> El {
        let theme = cx.theme();
        let store = cx.store();
        let scope = cx.scope();
        let is_checked = if self.has_handler {
            self.checked
        } else {
            store
                .get::<CheckableTagState>(scope, &self.key)
                .map_or(self.checked, |st| st.0)
        };
        let (bg, fg) = if self.disabled {
            (theme.color_bg_container_disabled, theme.color_text_disabled)
        } else if is_checked {
            (theme.primary.base, theme.components.button_primary_color)
        } else {
            (Color::TRANSPARENT, theme.color_text)
        };
        let mut lbl = text(self.label.clone()).font(theme.font_sm()).color(fg);
        if !self.disabled {
            lbl = lbl.group_color(if is_checked { fg } else { theme.primary.base });
        }
        let mut t = el()
            .key(self.key.clone())
            .role("checkbox")
            .label(self.label)
            .checked(is_checked)
            .w_fit()
            .px(7.0)
            .h(22.0)
            .center()
            .radius(theme.border_radius_sm)
            .fill(bg)
            .focusable(!self.disabled)
            .keyboard_focus_only()
            .child(lbl);
        if self.disabled {
            return t.disabled(true).cursor(Cursor::NotAllowed);
        }
        t = t
            .hover_group_pointer()
            .hover_fill(if is_checked {
                theme.primary.hover
            } else {
                theme.color_fill_secondary
            })
            .cursor(Cursor::Pointer);
        if self.has_handler {
            self.acts.apply(t, true)
        } else {
            let st = store.clone();
            let sc = scope.to_owned();
            let k = self.key;
            let initial = self.checked;
            t.on_press(rune::TxHandler::from_erased(move |_, _| {
                st.update(&sc, &k, || CheckableTagState(initial), |entry| {
                    entry.0 = !entry.0;
                });
            }))
        }
    }
}
