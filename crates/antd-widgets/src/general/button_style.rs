//! Style token resolution and `ButtonGroup` helper for `Button` (`General`).

use rune::{Color, El, Shadow, row};

use super::button::{ButtonColor, ButtonVariant};
use crate::context::UiCtx;
use crate::theme::AntTheme;
use crate::types::{hex, rgba};

pub(crate) struct ButtonStyleTokens {
    pub(crate) bg: Color,
    pub(crate) hover_bg: Color,
    pub(crate) active_bg: Color,
    pub(crate) fg: Color,
    pub(crate) hover_fg: Color,
    pub(crate) active_fg: Color,
    pub(crate) border: Option<Color>,
    pub(crate) hover_border: Option<Color>,
    pub(crate) active_border: Option<Color>,
    pub(crate) shadow: Option<Shadow>,
    pub(crate) wave_color: Option<Color>,
}

/// Inserts a space between exactly two Chinese Han characters (matching Ant Design `autoInsertSpace`).
pub(crate) fn format_cjk_label(label: &str, auto_insert_space: bool) -> String {
    if !auto_insert_space {
        return label.to_owned();
    }
    let mut chars = label.chars();
    let (Some(a), Some(b), None) = (chars.next(), chars.next(), chars.next()) else {
        return label.to_owned();
    };
    if is_cjk_han(a) && is_cjk_han(b) {
        format!("{a} {b}")
    } else {
        label.to_owned()
    }
}

fn is_cjk_han(ch: char) -> bool {
    matches!(ch, '\u{4E00}'..='\u{9FFF}')
}

pub(crate) fn resolve_button_tokens(
    theme: &AntTheme,
    variant: ButtonVariant,
    color_kind: ButtonColor,
    disabled: bool,
    ghost: bool,
) -> ButtonStyleTokens {
    let ramp = match color_kind {
        ButtonColor::Default => None,
        ButtonColor::Primary => Some(theme.primary),
        ButtonColor::Danger => Some(theme.error),
        ButtonColor::Preset(p) => Some(theme.preset(p)),
    };

    if disabled {
        let has_bg = matches!(
            variant,
            ButtonVariant::Solid | ButtonVariant::Outlined | ButtonVariant::Dashed | ButtonVariant::Filled
        ) && !ghost;
        let bg = if !has_bg {
            Color::TRANSPARENT
        } else {
            match variant {
                ButtonVariant::Outlined => theme
                    .components
                    .button_default_bg_disabled
                    .unwrap_or(theme.color_bg_container_disabled),
                ButtonVariant::Dashed => theme
                    .components
                    .button_dashed_bg_disabled
                    .or(theme.components.button_default_bg_disabled)
                    .unwrap_or(theme.color_bg_container_disabled),
                _ => theme.color_bg_container_disabled,
            }
        };
        let border = matches!(variant, ButtonVariant::Outlined | ButtonVariant::Dashed).then_some(
            theme
                .components
                .button_default_border_disabled
                .unwrap_or(theme.color_border),
        );
        return ButtonStyleTokens {
            bg,
            hover_bg: bg,
            active_bg: bg,
            fg: theme.color_text_disabled,
            hover_fg: theme.color_text_disabled,
            active_fg: theme.color_text_disabled,
            border,
            hover_border: None,
            active_border: None,
            shadow: None,
            wave_color: None,
        };
    }

    if ghost {
        let base_c = ramp.map(|r| r.base).unwrap_or(theme.color_text_light_solid);
        let hover_c = ramp.map(|r| r.hover).unwrap_or(theme.primary.hover);
        let active_c = ramp.map(|r| r.active).unwrap_or(theme.primary.active);
        let has_wave = !matches!(variant, ButtonVariant::Text | ButtonVariant::Link);
        return ButtonStyleTokens {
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
        };
    }

    match (variant, ramp) {
        (ButtonVariant::Solid, Some(r)) => {
            let fg = if color_kind == ButtonColor::Primary {
                theme.components.button_primary_color
            } else {
                theme.color_text_light_solid
            };
            ButtonStyleTokens {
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
                (hex(0xFFFFFF), rgba(255, 255, 255, 0.75), rgba(255, 255, 255, 0.95), hex(0x000000))
            } else {
                (hex(0x000000), rgba(0, 0, 0, 0.75), rgba(0, 0, 0, 0.95), hex(0xFFFFFF))
            };
            ButtonStyleTokens {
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
        (ButtonVariant::Outlined | ButtonVariant::Dashed, None) => ButtonStyleTokens {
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
                color: Color::BLACK.alpha(if theme.dark { 0.16 } else { 0.02 }),
                ..Shadow::default()
            }),
            wave_color: Some(theme.primary.base),
        },
        (ButtonVariant::Outlined | ButtonVariant::Dashed, Some(r)) => ButtonStyleTokens {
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
        (ButtonVariant::Filled, None) => ButtonStyleTokens {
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
        (ButtonVariant::Filled, Some(r)) => ButtonStyleTokens {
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
        (ButtonVariant::Text, None) => ButtonStyleTokens {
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
        (ButtonVariant::Text, Some(r)) => ButtonStyleTokens {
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
        (ButtonVariant::Link, None) => ButtonStyleTokens {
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
        (ButtonVariant::Link, Some(r)) => ButtonStyleTokens {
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

    pub fn build(self, _cx: &UiCtx) -> El {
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
