//! Shared picker state caches, 4-variant focus/open trigger chrome, placement anchoring,
//! mask editing, and format resolution for `DatePicker`, `RangePicker`, and `TimePicker`.

use std::cell::RefCell;
use std::collections::HashMap;

use rune::{Color, Cursor, El, Shadow, TextEdit, TextStyle, Tx, el};

use crate::data_entry::input::{
    field_colors, field_focus_halo, field_hover_border,
};
use super::picker_date_mod::{
    CalendarDate, PickerPanelMode, PickerPopupStyles, PickerStyles, RangePart,
};
use crate::data_entry::time_picker::{TimeValue, clear_time_picker_cache};
use crate::icons::AntIcon;
use crate::theme::AntTheme;
use crate::types::{Placement, ValidateStatus, Variant};

#[derive(Clone, Debug, Default)]
pub(crate) struct DateUiState {
    pub(crate) open: bool,
    pub(crate) value: Option<Option<CalendarDate>>,
    pub(crate) time: Option<TimeValue>,
    pub(crate) values: Option<Vec<CalendarDate>>,
    pub(crate) pending: Option<CalendarDate>,
    pub(crate) pending_time: Option<TimeValue>,
    pub(crate) view_month: Option<CalendarDate>,
    pub(crate) panel_mode: Option<PickerPanelMode>,
    pub(crate) mask_edit: Option<TextEdit>,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct RangeUiState {
    pub(crate) open: bool,
    pub(crate) range: Option<(Option<CalendarDate>, Option<CalendarDate>)>,
    pub(crate) open_snapshot: Option<(Option<CalendarDate>, Option<CalendarDate>)>,
    pub(crate) times: (Option<TimeValue>, Option<TimeValue>),
    pub(crate) view_month: Option<CalendarDate>,
    pub(crate) panel_mode: Option<PickerPanelMode>,
    pub(crate) active_part: RangePart,
    pub(crate) hover_date: Option<CalendarDate>,
    pub(crate) confirmed_start_in_session: bool,
    pub(crate) box_rect: Option<[f32; 4]>,
    pub(crate) popup_flipped_top: Option<bool>,
}

thread_local! {
    pub(crate) static DATE_UI: RefCell<HashMap<String, DateUiState>> = RefCell::new(HashMap::new());
    pub(crate) static RANGE_UI: RefCell<HashMap<String, RangeUiState>> = RefCell::new(HashMap::new());
}

/// Clears uncontrolled `DatePicker` / `RangePicker` / `TimePicker` state caches (for tests).
pub fn clear_picker_state_cache() {
    DATE_UI.with(|m| m.borrow_mut().clear());
    RANGE_UI.with(|m| m.borrow_mut().clear());
    clear_time_picker_cache();
    crate::motion::clear_picker_motion_cache();
}

pub(crate) fn get_date_ui(key: &str) -> DateUiState {
    DATE_UI.with(|m| m.borrow().get(key).cloned().unwrap_or_default())
}

pub(crate) fn update_date_ui(key: &str, f: impl FnOnce(&mut DateUiState)) {
    DATE_UI.with(|m| f(m.borrow_mut().entry(key.to_owned()).or_default()));
}

pub(crate) fn get_range_ui(key: &str) -> RangeUiState {
    RANGE_UI.with(|m| m.borrow().get(key).copied().unwrap_or_default())
}

pub(crate) fn update_range_ui(key: &str, f: impl FnOnce(&mut RangeUiState)) {
    RANGE_UI.with(|m| f(m.borrow_mut().entry(key.to_owned()).or_default()));
}

/// Shared Ant Design close-circle clear button inside picker triggers (`allow_clear`).
pub(crate) fn picker_clear_btn(
    key: String,
    label: &'static str,
    on_press: rune::TxHandler,
    theme: &AntTheme,
) -> El {
    el().key(key)
        .role("button")
        .label(label)
        .w(14.0)
        .h(14.0)
        .center()
        .cursor(Cursor::Pointer)
        .hover_group_pointer()
        .preserve_focus_on_press(true)
        .keyboard_focus_only()
        .on_press(on_press)
        .child(
            AntIcon::new(&crate::icons::CLOSE_CIRCLE_FILLED)
                .size(12.0)
                .color(theme.color_text_quaternary)
                .group_color(theme.color_text_tertiary)
                .build(theme),
        )
}

/// Applies exact Ant Design v6 4-variant trigger chrome (`TimePicker` compatibility wrapper).
pub(crate) fn style_picker_trigger(
    trigger: El,
    theme: &AntTheme,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    open: bool,
    on_toggle: Option<rune::TxHandler>,
) -> El {
    style_picker_trigger_styled(
        trigger,
        theme,
        variant,
        status,
        disabled,
        open,
        on_toggle,
        &PickerStyles::default(),
    )
}

/// Applies exact Ant Design v6 4-variant trigger chrome plus semantic [`PickerStyles`].
#[allow(clippy::too_many_arguments)]
pub(crate) fn style_picker_trigger_styled(
    mut trigger: El,
    theme: &AntTheme,
    variant: Variant,
    status: Option<ValidateStatus>,
    disabled: bool,
    open: bool,
    on_toggle: Option<rune::TxHandler>,
    styles: &PickerStyles,
) -> El {
    let (rest_bg, rest_border, accent, rest_hover_bg) =
        field_colors(theme, variant, status, disabled);
    let hover_b = field_hover_border(theme, status);
    let active = open && !disabled;
    let bw = styles.root_border_width.unwrap_or(1.0);

    let bg = styles.root_bg.unwrap_or_else(|| {
        if active && variant == Variant::Filled {
            theme.color_bg_container
        } else {
            rest_bg
        }
    });
    trigger = trigger.fill(bg).focusable(!disabled).keyboard_focus_only();

    if bw > 0.0 && (variant != Variant::Borderless || styles.root_border_color.is_some()) {
        let base_border = match variant {
            Variant::Filled if active => accent,
            Variant::Filled => rest_border.unwrap_or(Color::TRANSPARENT),
            _ if active => accent,
            _ => rest_border.unwrap_or(theme.color_border),
        };
        let eff_border = styles.root_border_color.unwrap_or(base_border);
        match variant {
            Variant::Underlined => {
                trigger = trigger.border_sides([0.0, 0.0, bw, 0.0], eff_border).border_layout();
                if !disabled {
                    trigger = trigger.hover_border(
                        styles
                            .root_border_color
                            .unwrap_or(if active { accent } else { hover_b }),
                    );
                }
            }
            Variant::Filled => {
                trigger = trigger.border(bw, eff_border).border_layout();
                if !disabled {
                    let hbg = styles.root_bg.unwrap_or_else(|| {
                        if active { theme.color_bg_container } else { rest_hover_bg }
                    });
                    trigger = trigger
                        .hover_border(
                            styles
                                .root_border_color
                                .unwrap_or(if active { accent } else { Color::TRANSPARENT }),
                        )
                        .hover_fill(hbg);
                }
            }
            Variant::Outlined => {
                trigger = trigger.border(bw, eff_border).border_layout();
                if !disabled {
                    let hbg = styles.root_bg.unwrap_or(rest_hover_bg);
                    trigger = trigger
                        .hover_border(
                            styles
                                .root_border_color
                                .unwrap_or(if active { accent } else { hover_b }),
                        )
                        .hover_fill(hbg);
                    if active {
                        trigger = trigger.box_shadow(Shadow {
                            spread: 2.0,
                            color: field_focus_halo(theme, status),
                            ..Shadow::default()
                        });
                    }
                }
            }
            Variant::Borderless => {
                if let Some(bc) = styles.root_border_color {
                    trigger = trigger.border(bw, bc).border_layout();
                }
            }
        }
    }

    if disabled {
        trigger.disabled(true).cursor(Cursor::NotAllowed)
    } else {
        trigger = trigger
            .hover_group_pointer()
            .hover_motion(
                crate::motion::picker_hover_anim(theme),
                crate::motion::picker_hover_anim(theme),
            )
            .cursor(Cursor::Pointer);
        if let Some(t) = on_toggle {
            trigger = trigger.on_press(t);
        }
        trigger
    }
}

/// Anchors and styles a picker popup with explicit `Placement` and semantic [`PickerPopupStyles`].
pub(crate) fn finish_picker_popup_placed(
    mut popup: El,
    trigger_key: String,
    placement: Placement,
    theme: &AntTheme,
    on_close: Option<rune::TxHandler>,
    popup_styles: &PickerPopupStyles,
    enter_tween: Option<&rune::Tween<f32>>,
) -> El {
    let (side, align) = placement.to_side_align();
    let radius = popup_styles.container_radius.unwrap_or(theme.border_radius_lg);
    let bg = popup_styles.container_bg.unwrap_or(theme.color_bg_elevated);
    popup = crate::motion::apply_picker_slide_transition(
        popup
            .hit()
            .on_press(rune::TxHandler::any(|tx: &mut Tx| tx.live_only()))
            .radius(radius)
            .fill(bg)
            .instant_changes()
            .anchored_fit(trigger_key.clone(), side, align, 4.0)
            .focus_return(trigger_key),
        placement,
        theme,
        enter_tween,
    );
    if let Some(bc) = popup_styles.container_border_color {
        let bw = popup_styles.container_border_width.unwrap_or(1.0);
        popup = popup.border(bw, bc).border_layout();
    } else if theme.dark {
        popup = popup.border(1.0, theme.color_border_secondary);
    }
    if let Some(cl) = on_close {
        popup = popup.on_escape_handler(cl);
    }
    theme.apply_shadow(popup, &theme.box_shadow_secondary)
}

pub(crate) fn finish_picker_popup(
    popup: El,
    trigger_key: String,
    theme: &AntTheme,
    on_close: Option<rune::TxHandler>,
    enter_tween: Option<&rune::Tween<f32>>,
) -> El {
    finish_picker_popup_placed(
        popup,
        trigger_key,
        Placement::BottomLeft,
        theme,
        on_close,
        &PickerPopupStyles::default(),
        enter_tween,
    )
}

/// Prefix/suffix input representation preserving theme token inheritance for icons and text.
pub(crate) enum PickerAffix {
    Custom(El),
    Text(String),
    Icon(&'static rune::Icon),
}

pub(crate) fn picker_prefix_color(
    theme: &AntTheme,
    status: Option<ValidateStatus>,
    disabled: bool,
) -> Color {
    if disabled {
        theme.color_text_disabled
    } else {
        match status {
            Some(ValidateStatus::Error) => theme.error.base,
            Some(ValidateStatus::Warning) => theme.warning.base,
            _ => theme.color_text,
        }
    }
}

pub(crate) fn picker_suffix_color(
    theme: &AntTheme,
    status: Option<ValidateStatus>,
    disabled: bool,
) -> Color {
    if disabled {
        theme.color_text_disabled
    } else {
        match status {
            Some(ValidateStatus::Error) => theme.error.base,
            Some(ValidateStatus::Warning) => theme.warning.base,
            _ => theme.color_text_quaternary,
        }
    }
}

/// Wraps prefix or suffix content in an inheriting color container matching Ant Design token behavior.
pub(crate) fn wrap_picker_affix(content: El, color: Color, opacity: Option<f32>) -> El {
    let mut c = rune::row().center_y().color(color).child(content);
    if let Some(op) = opacity {
        c = c.opacity(op.clamp(0.0, 1.0));
    }
    c
}

/// Builds a picker prefix or suffix node with explicit icon/text color cascade and optional opacity.
pub(crate) fn build_picker_affix(
    affix: PickerAffix,
    font: TextStyle,
    color: Color,
    opacity: Option<f32>,
    theme: &AntTheme,
) -> El {
    let mut node = match affix {
        PickerAffix::Icon(g) => AntIcon::new(g).size(14.0).color(color).build(theme),
        PickerAffix::Text(s) => rune::text(s).font(font).color(color),
        PickerAffix::Custom(el) => wrap_picker_affix(el, color, None),
    };
    if let Some(op) = opacity {
        node = node.opacity(op.clamp(0.0, 1.0));
    }
    node
}

/// Renders suffix with optional hover/open-overlaid clear button (`ant-picker-clear` over `ant-picker-suffix`).
pub(crate) fn build_suffix_with_clear(suf_el: El, clear_btn: Option<El>, is_open: bool) -> El {
    let Some(btn) = clear_btn else {
        return suf_el;
    };
    rune::row()
        .shrink()
        .min_w(14.0)
        .min_h(14.0)
        .center_y()
        .child(suf_el.group_opacity(if is_open { 0.0 } else { 1.0 }, 0.0))
        .child(
            el().pin(None, Some(0.0), Some(0.0), Some(0.0))
                .w(14.0)
                .h_full()
                .center()
                .group_opacity(if is_open { 1.0 } else { 0.0 }, 1.0)
                .child(btn),
        )
}

/// Formats typed digits into an Ant Design mask template (`YYYY-MM-DD`, `YYYY-MM-DD HH:mm:ss`, etc.).
pub(crate) fn apply_mask_edit(prev: &str, next_raw: &str, pattern: &str) -> String {
    if next_raw.is_empty() {
        return String::new();
    }
    let seps: Vec<(usize, char)> = mask_separators(pattern);
    let max_digits = pattern_digit_count(pattern);
    let mut digits: String = next_raw.chars().filter(|c| c.is_ascii_digit()).take(max_digits).collect();
    // Allow natural Backspace across a separator: if user deleted a trailing separator, pop 1 digit.
    let prev_digits: String = prev.chars().filter(|c| c.is_ascii_digit()).collect();
    if next_raw.len() < prev.len() && digits.len() == prev_digits.len() && !digits.is_empty() {
        digits.pop();
    }
    if digits.is_empty() {
        return String::new();
    }
    let mut out = String::with_capacity(pattern.len());
    let dchars: Vec<char> = digits.chars().collect();
    let mut sep_idx = 0usize;
    for (idx, ch) in dchars.iter().enumerate() {
        out.push(*ch);
        let di = idx + 1;
        if let Some(&(pos, sep)) = seps.get(sep_idx)
            && di == pos
            && di < max_digits
        {
            out.push(sep);
            sep_idx += 1;
        }
    }
    out
}

fn pattern_digit_count(pattern: &str) -> usize {
    let mut count = 0usize;
    let mut i = 0usize;
    let b = pattern.as_bytes();
    while i < b.len() {
        if pattern[i..].starts_with("BBBB") || pattern[i..].starts_with("YYYY") {
            count += 4;
            i += 4;
        } else if ["YY", "MM", "DD", "HH", "mm", "ss"].iter().any(|t| pattern[i..].starts_with(t)) {
            count += 2;
            i += 2;
        } else {
            i += 1;
        }
    }
    count.max(8)
}

fn mask_separators(pattern: &str) -> Vec<(usize, char)> {
    let mut seps = Vec::new();
    let mut digits_so_far = 0usize;
    let mut i = 0usize;
    while i < pattern.len() {
        let rest = &pattern[i..];
        if rest.starts_with("BBBB") || rest.starts_with("YYYY") {
            digits_so_far += 4;
            i += 4;
        } else if ["YY", "MM", "DD", "HH", "mm", "ss"].iter().any(|t| rest.starts_with(t)) {
            digits_so_far += 2;
            i += 2;
        } else if let Some(ch) = rest.chars().next() {
            if digits_so_far > 0 {
                seps.push((digits_so_far, ch));
            }
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    seps
}
