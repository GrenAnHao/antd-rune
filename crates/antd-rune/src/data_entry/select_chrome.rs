//! Shared trigger chrome, palette, clear button, and popup container helpers for `Select`
//! and `AutoComplete`.

use std::cell::RefCell;
use std::collections::HashMap;

use rune::{Color, Cursor, El, Transition, col, el};

use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::{ComponentSize, ValidateStatus, Variant};

thread_local! {
    /// Last laid-out width of each mounted `Select` / `AutoComplete` trigger keyed by trigger key.
    static SELECT_TRIGGER_WIDTHS: RefCell<HashMap<String, f32>> = RefCell::new(HashMap::new());
}

pub(crate) fn record_trigger_width(trigger_key: String, width: f32) -> bool {
    SELECT_TRIGGER_WIDTHS.with(|m| {
        let mut map = m.borrow_mut();
        let prev = map.insert(trigger_key, width);
        prev.is_none_or(|p| (p - width).abs() > 0.5)
    })
}

pub(crate) fn measured_or_width(trigger_key: &str, explicit: Option<f32>) -> f32 {
    SELECT_TRIGGER_WIDTHS
        .with(|m| m.borrow().get(trigger_key).copied())
        .filter(|&w| w > 40.0)
        .or(explicit)
        .unwrap_or(200.0)
}

pub(crate) fn measured_trigger_width(trigger_key: &str) -> f32 {
    measured_or_width(trigger_key, None)
}

pub(crate) fn size_radius(theme: &AntTheme, size: ComponentSize, variant: Variant) -> f32 {
    if variant == Variant::Underlined {
        return 0.0;
    }
    match size {
        ComponentSize::Small => theme.border_radius_sm,
        ComponentSize::Middle => theme.border_radius,
        ComponentSize::Large => theme.border_radius_lg,
    }
}

pub(crate) struct SelectPalette {
    pub(crate) bg: Color,
    pub(crate) hover_bg: Color,
    pub(crate) border: Option<Color>,
    pub(crate) hover_border: Color,
    pub(crate) outline: Option<Color>,
}

pub(crate) fn select_palette(
    theme: &AntTheme,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    open: bool,
) -> SelectPalette {
    let (active_border, hover_border, outline) = match status {
        Some(ValidateStatus::Error) => (theme.error.base, theme.error.border_hover, Some(theme.error.base)),
        Some(ValidateStatus::Warning) => (theme.warning.base, theme.warning.hover, Some(theme.warning.base)),
        _ => (theme.primary.base, theme.primary.hover, Some(theme.primary.base)),
    };
    if disabled {
        let bg = if variant == Variant::Borderless {
            Color::TRANSPARENT
        } else {
            theme.color_bg_container_disabled
        };
        let border = (variant != Variant::Borderless).then_some(theme.color_border);
        return SelectPalette {
            bg,
            hover_bg: bg,
            border,
            hover_border: theme.color_border,
            outline: None,
        };
    }
    let status_border = match status {
        Some(ValidateStatus::Error) => theme.error.base,
        Some(ValidateStatus::Warning) => theme.warning.base,
        _ => theme.color_border,
    };
    match variant {
        Variant::Outlined => SelectPalette {
            bg: theme.components.input_bg,
            hover_bg: theme.components.input_bg,
            border: Some(if open { active_border } else { status_border }),
            hover_border,
            outline,
        },
        Variant::Filled => {
            let (rest_bg, h_bg) = match status {
                Some(ValidateStatus::Error) => (theme.error.bg, theme.error.bg_hover),
                Some(ValidateStatus::Warning) => (theme.warning.bg, theme.warning.bg_hover),
                _ => (theme.color_fill_tertiary, theme.color_fill_secondary),
            };
            SelectPalette {
                bg: if open { theme.color_bg_container } else { rest_bg },
                hover_bg: if open { theme.color_bg_container } else { h_bg },
                border: Some(if open { active_border } else { Color::TRANSPARENT }),
                hover_border: if open { active_border } else { Color::TRANSPARENT },
                outline: None,
            }
        }
        Variant::Borderless => SelectPalette {
            bg: Color::TRANSPARENT,
            hover_bg: Color::TRANSPARENT,
            border: None,
            hover_border: Color::TRANSPARENT,
            outline: None,
        },
        Variant::Underlined => SelectPalette {
            bg: theme.components.input_bg,
            hover_bg: theme.components.input_bg,
            border: Some(if open { active_border } else { status_border }),
            hover_border,
            outline: None,
        },
    }
}

pub(crate) fn apply_field_frame(
    mut box_el: El,
    theme: &AntTheme,
    variant: Variant,
    pal: &SelectPalette,
    disabled: bool,
    open: bool,
) -> El {
    box_el = box_el.fill(pal.bg);
    match (variant, pal.border) {
        (Variant::Underlined, Some(b)) => {
            box_el = box_el.border_sides([0.0, 0.0, 1.0, 0.0], b).border_layout();
            if !disabled {
                box_el = box_el.hover_border(pal.hover_border);
            }
        }
        (_, Some(b)) => {
            box_el = box_el.border(1.0, b).border_layout();
            if !disabled {
                box_el = box_el.hover_border(pal.hover_border).hover_fill(pal.hover_bg);
                if open && let Some(oc) = pal.outline {
                    box_el = box_el.box_shadow(rune::Shadow {
                        spread: 2.0,
                        color: oc.alpha(if theme.dark { 0.24 } else { 0.10 }),
                        ..rune::Shadow::default()
                    });
                }
            }
        }
        _ => {}
    }
    box_el
}

pub(crate) fn clear_button(
    key: String,
    label: &'static str,
    on_clear: Option<rune::TxHandler>,
    theme: &AntTheme,
) -> El {
    clear_button_with_icon(
        key,
        label,
        &crate::icons::CLOSE_CIRCLE_FILLED,
        true,
        on_clear,
        theme,
    )
}

pub(crate) fn clear_button_with_icon(
    key: String,
    label: &'static str,
    icon_glyph: &'static rune::Icon,
    focusable: bool,
    on_clear: Option<rune::TxHandler>,
    theme: &AntTheme,
) -> El {
    let mut clr = el()
        .key(key)
        .role("button")
        .label(label)
        .w(16.0)
        .h(16.0)
        .center()
        .hover_group_pointer()
        .cursor(Cursor::Pointer)
        .focusable(focusable)
        .preserve_focus_on_press(true)
        .keyboard_focus_only()
        .child(
            AntIcon::new(icon_glyph)
                .size(12.0)
                .color(theme.color_text_quaternary)
                .group_color(theme.color_text_tertiary)
                .build(theme),
        );
    if let Some(h) = on_clear {
        clr = clr.on_press(h);
    }
    clr
}

pub(crate) fn popup_frame(
    popup_key: String,
    anchor_key: String,
    on_close: Option<rune::TxHandler>,
    theme: &AntTheme,
) -> El {
    let pop_w = measured_trigger_width(&anchor_key);
    let mut popup = col()
        .key(popup_key)
        .role("listbox")
        .min_w(pop_w)
        .padding(4.0)
        .gap(2.0)
        .radius(theme.border_radius_lg)
        .fill(theme.color_bg_elevated)
        .transition(Transition::offset(0.0, -4.0).combined(Transition::opacity()))
        .anchored_fit(anchor_key.clone(), rune::Side::Bottom, rune::Align::Start, 4.0)
        .focus_return(anchor_key);
    if theme.dark {
        popup = popup.border(1.0, theme.color_border_secondary);
    }
    popup = theme.apply_shadow(popup, &theme.box_shadow_secondary);
    if let Some(close_h) = on_close {
        popup = popup.on_escape_handler(close_h);
    }
    popup
}
